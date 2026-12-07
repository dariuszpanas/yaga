#[cfg(feature = "process")]
use super::remote;
use super::{Snapshot, evaluate, in_progress};
use crate::agent_review::{Outcome, Policy};
#[cfg(feature = "process")]
use crate::gh::{PullRequest, StdoutLimit};
use serde_json::{Value, json};
use std::path::Path;

fn policy() -> Policy {
    Policy::parse(
        b"[agent-review]\nversion=1\nrequired=['codex']\n",
        Path::new("review.toml"),
    )
    .unwrap()
}
fn document(policy: &Policy) -> Value {
    json!({"version":1,"number":7,"head_sha":"a".repeat(40),"base_sha":"b".repeat(40),"plan_digest":policy.digest()})
}
fn summary(doc: &Value, policy: &Policy) -> (Outcome, String) {
    let snapshot = Snapshot::parse(doc, "snapshot").unwrap();
    let mut aggregate = evaluate(policy, &snapshot).unwrap();
    (
        aggregate.state,
        aggregate.results.remove(0).summary.unwrap(),
    )
}
const CODEX: &str = "chatgpt-codex-connector[bot]";

// Public provider payloads captured from dariuszpanas/pyrn#125 on 2026-12-04:
// issuecomment-7425647478 (security receipt) and issuecomment-7425560371 (summary).
fn security_document(policy: &Policy, with_summary: bool) -> Value {
    let mut doc = document(policy);
    doc["number"] = json!(125);
    doc["head_sha"] = json!("98f3e60764dda3342491a47ffb4d49a94c585972");
    doc["head_committed_at"] = json!("2026-12-04T21:00:00Z");
    let receipt: Value = serde_json::from_str(include_str!(
        "../../tests/fixtures/codex-security-receipt.json"
    ))
    .unwrap();
    doc["issue_comments"] = json!([receipt]);
    if with_summary {
        let state: Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/codex-completed-summary.json"
        ))
        .unwrap();
        doc["issue_comments"].as_array_mut().unwrap().push(state);
    }
    doc
}

#[test]
fn authentic_security_receipt_is_neutral_alongside_the_captured_clean_summary() {
    let p = policy();
    let mut doc = security_document(&p, true);
    assert_eq!(
        summary(&doc, &p),
        (
            Outcome::Passed,
            format!("{CODEX} completed review with no findings on head 98f3e60764dd")
        )
    );
    // Neither a full SHA, CRLF line endings, nor manual triggering changes its meaning.
    let original = doc["issue_comments"][0]["body"]
        .as_str()
        .unwrap()
        .to_owned();
    for body in [
        original.replace("98f3e60764`", "98f3e60764dda3342491a47ffb4d49a94c585972`"),
        original.replace('\n', "\r\n"),
        original.replace(" · _Automatically triggered_", ""),
    ] {
        doc["issue_comments"][0]["body"] = json!(body);
        assert_eq!(summary(&doc, &p).0, Outcome::Passed);
    }
    let alone = security_document(&p, false);
    assert_eq!(
        summary(&alone, &p).0,
        Outcome::Pending,
        "a clean security receipt cannot approve a code review"
    );
}

#[test]
fn security_receipt_cannot_clear_findings_or_pending_review() {
    let p = policy();
    let mut doc = security_document(&p, false);
    doc["reviews"] = json!([{"id":3,"author_login":CODEX,"author_id":199175422,
        "state":"CHANGES_REQUESTED","submitted_at":"2026-12-04T22:00:00Z","commit_id":doc["head_sha"]}]);
    assert_eq!(summary(&doc, &p).0, Outcome::Failed);
    doc["reviews"] = json!([]);
    doc["review_comments"] = json!([{"id":4,"author_login":CODEX,"author_id":199175422,
        "created_at":"2026-12-04T22:00:00Z","commit_id":doc["head_sha"],"path":"src/main.rs","body":"P1: a finding"}]);
    assert_eq!(summary(&doc, &p).0, Outcome::Failed);
    for (status, any, unresolved, expected) in [
        ("completed", true, true, Outcome::Failed),
        ("running", false, false, Outcome::Pending),
    ] {
        let mut doc = security_document(&p, true);
        doc["issue_comments"][1]["body"] = json!(format!(
            "<!-- codex-review-state:v1 {} -->",
            json!({"code_review":{"commit_sha":doc["head_sha"],"status":status,
                "has_any_findings":any,"has_unresolved_findings":unresolved}})
        ));
        assert_eq!(summary(&doc, &p).0, expected);
    }
}

#[test]
fn stale_security_receipt_cannot_suppress_a_later_current_head_finding() {
    let p = policy();
    let mut doc = security_document(&p, true);
    // A clean state at 22:12 cannot clear the new current-head finding at 22:13.
    let finding = json!({"id":7425647500_u64,"author_login":CODEX,"author_id":199175422,
        "app_id":1144995,"created_at":"2026-12-04T22:13:00Z",
        "body":"A new issue requires a fix.\n\n**Reviewed commit:** `98f3e60764`"});
    doc["issue_comments"].as_array_mut().unwrap().push(finding);
    assert_eq!(summary(&doc, &p).0, Outcome::Failed);
    // A delayed receipt for an older head is informational too, not a stale watermark
    // that can remove the current-head finding from the evaluator's evidence set.
    let original = doc["issue_comments"][0]["body"]
        .as_str()
        .unwrap()
        .to_owned();
    for commit in ["aaaaaaaaaa", "98f3e60764"] {
        doc["issue_comments"][0]["body"] = json!(original.replace("98f3e60764", commit));
        doc["issue_comments"][0]["created_at"] = json!("2026-12-04T22:14:00Z");
        doc["issue_comments"][0]["updated_at"] = json!("2026-12-04T22:14:00Z");
        assert_eq!(
            summary(&doc, &p).0,
            Outcome::Failed,
            "receipt for {commit} cleared findings"
        );
    }
    // Invalid or findings-bearing receipts are no more authoritative as a watermark.
    for body in [
        original.replace(
            "No security issues were found",
            "Security issues were found",
        ),
        format!("{original}\n\nCodex Review: Didn't find any major issues."),
    ] {
        doc["issue_comments"][0]["body"] = json!(body.replace("98f3e60764", "aaaaaaaaaa"));
        assert_eq!(summary(&doc, &p).0, Outcome::Failed);
    }
}

#[test]
fn mixed_security_receipt_and_state_is_rejected_before_commit_filtering() {
    let p = policy();
    for receipt_commit in ["aaaaaaaaaa", "98f3e60764"] {
        for section in ["code_review", "security_review"] {
            for status in ["completed", "running"] {
                let mut doc = security_document(&p, true);
                let receipt = doc["issue_comments"][0]["body"]
                    .as_str()
                    .unwrap()
                    .replace("98f3e60764", receipt_commit);
                let state = json!({section: {"commit_sha":doc["head_sha"],"status":status,
                    "has_any_findings":true,"has_unresolved_findings":true}});
                doc["issue_comments"][0]["body"] = json!(format!(
                    "{receipt}\n\n<!-- codex-review-state:v1 {state} -->"
                ));
                doc["issue_comments"][0]["created_at"] = json!("2026-12-04T22:14:00Z");
                doc["issue_comments"][0]["updated_at"] = json!("2026-12-04T22:14:00Z");
                let error = evaluate(&p, &Snapshot::parse(&doc, "fixture").unwrap())
                    .expect_err("mixed receipts must not hide newer negative state");
                assert!(
                    error
                        .to_string()
                        .contains("mixes security receipt and review state")
                );
            }
        }
    }
    for marker in [
        "<!-- codex-review-state:v1 {invalid} -->",
        "<!-- codex-review-state:v2 {} -->",
        "<!-- codex-review-state:v1",
    ] {
        let mut doc = security_document(&p, true);
        doc["issue_comments"][0]["body"] = json!(format!(
            "{}\n\n{marker}",
            doc["issue_comments"][0]["body"].as_str().unwrap()
        ));
        assert!(evaluate(&p, &Snapshot::parse(&doc, "fixture").unwrap()).is_err());
    }
}

#[test]
fn malformed_or_findings_security_receipts_never_inherit_clean_summary_approval() {
    let p = policy();
    let mut doc = security_document(&p, true);
    let original = doc["issue_comments"][0]["body"]
        .as_str()
        .unwrap()
        .to_owned();
    let bodies = [
        original.replace(
            "No security issues were found",
            "Security issues were found",
        ),
        original.replace("<!-- codex-review-receipt:v1 -->", ""),
        original.replace("codex-review-receipt:v1", "codex-review-receipt:v2"),
        original.replace("**Reviewed commit:** `98f3e60764`", ""),
        original.replace("https://chatgpt.com/", "https://example.com/"),
        original.replace("<br/>", "<br/>\n\nP1: fix an authorization bypass"),
        format!("{original}\n\n![P1 Badge](x) A security finding"),
        format!("{original}\n\nCodex Review: Didn't find any major issues."),
        format!(
            "{}\n\nCodex Review: Didn't find any major issues.",
            original.to_ascii_uppercase()
        ),
        format!("```markdown\n{original}\n```"),
        original.replace("\n", "\n> "),
    ];
    for body in bodies {
        doc["issue_comments"][0]["body"] = json!(body);
        assert_eq!(
            summary(&doc, &p).0,
            Outcome::Failed,
            "body: {}",
            doc["issue_comments"][0]["body"]
        );
    }
    doc["issue_comments"][0]["body"] =
        json!(format!("{original}\n\n**Reviewed commit:** `98f3e60764`"));
    let error = evaluate(&p, &Snapshot::parse(&doc, "fixture").unwrap()).unwrap_err();
    assert!(
        error
            .to_string()
            .contains("multiple Reviewed commit markers")
    );
}

#[test]
fn security_receipt_requires_authentic_unchanged_metadata_and_current_unique_commit() {
    let p = policy();
    for (field, value) in [
        ("author_id", json!(11)),
        ("app_id", json!(11)),
        ("author_id", Value::Null),
        ("app_id", Value::Null),
        ("updated_at", json!("2026-12-04T22:12:01Z")),
        ("updated_at", Value::Null),
    ] {
        let mut doc = security_document(&p, true);
        doc["issue_comments"][0][field] = value;
        assert!(
            evaluate(&p, &Snapshot::parse(&doc, "fixture").unwrap()).is_err(),
            "{field}: {doc}"
        );
    }
    let mut doc = security_document(&p, false);
    doc["issue_comments"][0]["author_login"] = json!("some-other-bot[bot]");
    assert_eq!(summary(&doc, &p).0, Outcome::Pending);
    let mut doc = security_document(&p, false);
    doc["head_sha"] = json!("c".repeat(40));
    assert_eq!(summary(&doc, &p).0, Outcome::Pending);
    let mut doc = security_document(&p, false);
    doc["head_committed_at"] = json!("2026-12-04T22:12:01Z");
    assert_eq!(summary(&doc, &p).0, Outcome::Pending);
    let mut doc = security_document(&p, true);
    doc["reviews"] = json!([{"id":3,"author_login":CODEX,"author_id":199175422,
        "state":"APPROVED","submitted_at":"2026-12-04T21:00:00Z",
        "commit_id":format!("98f3e60764{}", "0".repeat(30))}]);
    let error = evaluate(&p, &Snapshot::parse(&doc, "fixture").unwrap()).unwrap_err();
    assert!(
        error
            .to_string()
            .contains("ambiguous Reviewed commit prefix")
    );
}

#[test]
fn head_bound_approval_survives_old_reviews_and_rejects_an_impostor() {
    let p = policy();
    let mut doc = document(&p);
    doc["reviews"] = json!([
        {"id":3,"author_login":CODEX,"author_id":199175422,"state":"APPROVED","submitted_at":"2026-11-01T03:00:00Z","commit_id":doc["head_sha"]},
        {"id":9,"author_login":CODEX,"author_id":199175422,"state":"CHANGES_REQUESTED","submitted_at":"2026-11-02T04:00:00Z","commit_id":doc["base_sha"]}
    ]);
    assert_eq!(
        summary(&doc, &p),
        (
            Outcome::Passed,
            format!("{CODEX} approved head aaaaaaaaaaaa")
        )
    );
    doc["reviews"][0]["author_id"] = json!(11);
    let error = evaluate(&p, &Snapshot::parse(&doc, "snapshot").unwrap()).unwrap_err();
    assert_eq!(
        error.to_string(),
        format!("review for {CODEX} has an unexpected author_id")
    );
}

#[test]
fn unbound_reactions_require_an_explicit_head_time() {
    let p = policy();
    let mut doc = document(&p);
    doc["reactions"] = json!([{"id":1,"author_login":CODEX,"author_id":199175422,"content":"+1","created_at":"2026-11-02T18:00:01Z"}]);
    assert_eq!(summary(&doc, &p).0, Outcome::Pending);
    // Week date with timezone offset and a basic timestamp represent the same second.
    doc["head_committed_at"] = json!("2026-W45-1T19:00:01+01");
    assert_eq!(summary(&doc, &p).0, Outcome::Pending);
    doc["head_committed_at"] = json!("20261102T180000Z");
    assert_eq!(summary(&doc, &p).0, Outcome::Passed);
}

#[test]
fn requested_reviewers_win_over_a_head_bound_completion_for_polling() {
    let p = policy();
    let mut doc = document(&p);
    doc["requested_reviewers"] = json!([{"author_login":CODEX,"author_id":199175422}]);
    doc["reviews"] = json!([{"id":3,"author_login":CODEX,"author_id":199175422,"state":"APPROVED","submitted_at":"2026-11-01T03:00:00Z","commit_id":doc["head_sha"]}]);
    let snapshot = Snapshot::parse(&doc, "snapshot").unwrap();
    let report = evaluate(&p, &snapshot).unwrap();
    assert!(in_progress(&snapshot, &report, &p));
    doc["draft"] = json!(true);
    let draft = Snapshot::parse(&doc, "snapshot").unwrap();
    assert!(!in_progress(&draft, &report, &p));
}

#[test]
fn summaries_fail_closed_on_ambiguous_markers_and_contradictory_flags() {
    let p = policy();
    let mut doc = document(&p);
    let marker = format!(
        "<!-- codex-review-state:v1 {} -->",
        json!({"code_review":{"commit_sha":doc["head_sha"],"status":"completed","has_any_findings":false,"has_unresolved_findings":true}})
    );
    doc["issue_comments"] = json!([{"id":1,"author_login":CODEX,"author_id":199175422,"app_id":1144995,"created_at":"2026-11-02T18:00:00Z","body":marker}]);
    let check = |d: &Value| {
        evaluate(&p, &Snapshot::parse(d, "fixture").unwrap())
            .unwrap_err()
            .to_string()
    };
    assert_eq!(
        check(&doc),
        "issue comment 1 code_review finding flags are contradictory"
    );
    doc["issue_comments"][0]["body"] = json!(marker.repeat(2));
    assert_eq!(
        check(&doc),
        "issue comment 1 contains multiple codex-review-state markers"
    );
}

#[test]
fn rejects_duplicate_json_incomplete_pages_and_plan_changes() {
    assert!(
        Snapshot::from_bytes(br#"{"version":1,"version":1}"#, "input")
            .unwrap_err()
            .contains("not valid JSON")
    );
    let p = policy();
    let mut doc = document(&p);
    doc["review_comments"] = json!(vec![Value::Null; 100]);
    assert!(
        Snapshot::parse(&doc, "input")
            .unwrap_err()
            .contains("page is incomplete")
    );
    let mut doc = document(&p);
    doc["plan_digest"] = json!("0".repeat(64));
    assert_eq!(
        evaluate(&p, &Snapshot::parse(&doc, "input").unwrap())
            .unwrap_err()
            .kind(),
        "configuration"
    );
}

#[cfg(feature = "process")]
#[test]
fn remote_collection_authenticates_identity_before_reading_evidence() {
    let p = policy();
    let reference = PullRequest::parse("7", Some("owner/repo")).unwrap();
    let mut reads = Vec::new();
    let result = remote::collect(&reference, &p.digest(), false, &mut |endpoint, limit| {
        reads.push((endpoint.to_owned(), limit));
        Ok(json!({"number":7,"html_url":"https://github.com/other/repo/pull/7"}))
    });
    assert_eq!(
        result.unwrap_err(),
        "gh returned a different pull-request identity"
    );
    assert_eq!(
        reads,
        [("repos/owner/repo/pulls/7".into(), StdoutLimit::Default)]
    );
}

#[cfg(feature = "process")]
#[test]
fn remote_collection_assigns_page_stdout_limits_and_drops_large_diff_hunks() {
    let p = policy();
    let head = "a".repeat(40);
    let old = "b".repeat(40);
    let base = "c".repeat(40);
    let reference = PullRequest::parse("210", Some("owner/repo")).unwrap();
    let large_hunk = "x".repeat(262_144);
    let mut reads = Vec::new();
    let (snapshot, raw_reviews) =
        remote::collect(&reference, &p.digest(), true, &mut |endpoint, limit| {
            reads.push((endpoint.to_owned(), limit));
            match endpoint {
                "repos/owner/repo/pulls/210" => Ok(json!({
                    "number": 210,
                    "html_url": "https://github.com/owner/repo/pull/210",
                    "state": "open",
                    "draft": false,
                    "head": {"sha": head},
                    "base": {"sha": base},
                    "requested_reviewers": []
                })),
                "repos/owner/repo/pulls/210/comments?per_page=100" => {
                    let comments: Vec<_> = (1..=4_u64)
                        .map(|id| {
                            json!({
                                "id": id,
                                "pull_request_review_id": 10,
                                "user": {"login": CODEX, "id": 199175422},
                                "original_commit_id": old,
                                "commit_id": old,
                                "created_at": "2026-12-07T10:00:00Z",
                                "path": "src/parser.rs",
                                "body": "Previous round inline note",
                                "diff_hunk": large_hunk
                            })
                        })
                        .collect();
                    let wire = serde_json::to_vec(&comments).unwrap();
                    assert!(wire.len() > StdoutLimit::Default.bytes());
                    assert!(wire.len() <= limit.bytes());
                    Ok(Value::Array(comments))
                }
                "repos/owner/repo/issues/210/comments?per_page=100" => Ok(json!([
                    {
                        "id": 99,
                        "user": {"login": CODEX, "id": 199175422},
                        "performed_via_github_app": {"id": 1144995},
                        "created_at": "2026-12-07T12:00:00Z",
                        "updated_at": "2026-12-07T12:00:00Z",
                        "body": format!(
                            "<!-- codex-review-state:v1 {} -->",
                            json!({"code_review":{"commit_sha":head,"status":"completed",
                                "has_any_findings":false,"has_unresolved_findings":false}})
                        )
                    }
                ])),
                "repos/owner/repo/issues/210/reactions?per_page=100" => Ok(json!([])),
                ep if ep.ends_with("/check-runs?per_page=100") => {
                    Ok(json!({"total_count": 0, "check_runs": []}))
                }
                "repos/owner/repo/pulls/210/reviews?per_page=100" => Ok(json!([
                    {
                        "id": 10,
                        "user": {"login": CODEX, "id": 199175422},
                        "state": "COMMENTED",
                        "commit_id": old,
                        "submitted_at": "2026-12-07T10:00:00Z",
                        "body": "Prior review round"
                    }
                ])),
                other => panic!("unexpected endpoint: {other}"),
            }
        })
        .unwrap();
    assert_eq!(
        reads,
        [
            ("repos/owner/repo/pulls/210".into(), StdoutLimit::Default),
            (
                "repos/owner/repo/pulls/210/comments?per_page=100".into(),
                StdoutLimit::ReviewCommentsPage
            ),
            (
                "repos/owner/repo/issues/210/comments?per_page=100".into(),
                StdoutLimit::CollectionPage
            ),
            (
                "repos/owner/repo/issues/210/reactions?per_page=100".into(),
                StdoutLimit::Default
            ),
            (
                format!("repos/owner/repo/commits/{head}/check-runs?per_page=100"),
                StdoutLimit::CollectionPage
            ),
            (
                "repos/owner/repo/pulls/210/reviews?per_page=100".into(),
                StdoutLimit::CollectionPage
            ),
        ]
    );
    assert_eq!(raw_reviews.as_array().unwrap().len(), 1);
    assert_eq!(evaluate(&p, &snapshot).unwrap().state, Outcome::Passed);
}

#[cfg(feature = "process")]
#[test]
fn remote_collection_fails_fast_on_incomplete_inline_comment_page() {
    let p = policy();
    let reference = PullRequest::parse("8", Some("owner/repo")).unwrap();
    let mut reads = Vec::new();
    let error = remote::collect(&reference, &p.digest(), true, &mut |endpoint, _limit| {
        reads.push(endpoint.to_owned());
        match endpoint {
            "repos/owner/repo/pulls/8" => Ok(json!({
                "number": 8,
                "html_url": "https://github.com/owner/repo/pull/8",
                "state": "open",
                "draft": false,
                "head": {"sha": "a".repeat(40)},
                "base": {"sha": "b".repeat(40)}
            })),
            "repos/owner/repo/pulls/8/comments?per_page=100" => Ok(json!(vec![Value::Null; 100])),
            other => panic!("should stop before fetching {other}"),
        }
    })
    .unwrap_err();
    assert!(error.contains("page is incomplete"));
    assert_eq!(
        reads,
        [
            "repos/owner/repo/pulls/8",
            "repos/owner/repo/pulls/8/comments?per_page=100",
        ]
    );
}

#[cfg(feature = "process")]
#[test]
fn snapshot_load_resolves_symlinks_and_rejects_directories() {
    let dir = tempfile::tempdir().unwrap();
    let p = policy();
    let snap = dir.path().join("snap.json");
    std::fs::write(&snap, document(&p).to_string()).unwrap();
    assert_eq!(Snapshot::load(&snap).unwrap().number(), 7);
    assert!(Snapshot::load(dir.path()).is_err());
    #[cfg(unix)]
    {
        let link = dir.path().join("link.json");
        std::os::unix::fs::symlink(&snap, &link).unwrap();
        assert_eq!(Snapshot::load(&link).unwrap().number(), 7);
    }
}
