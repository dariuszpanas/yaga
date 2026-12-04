mod common;

use common::{run, stderr_str, stdout_json, write_file};
use serde_json::{Value, json};

#[test]
fn captured_security_receipt_preserves_clean_review_exit_and_cannot_approve_alone() {
    let dir = tempfile::tempdir().unwrap();
    let policy_bytes = b"[agent-review]\nversion=1\nrequired=['codex']\n";
    write_file(dir.path(), "review.toml", policy_bytes);
    let policy =
        yaga_core::agent_review::Policy::parse(policy_bytes, std::path::Path::new("review.toml"))
            .unwrap();
    let receipt: Value = serde_json::from_str(include_str!(
        "../../yaga-core/tests/fixtures/codex-security-receipt.json"
    ))
    .unwrap();
    let state: Value = serde_json::from_str(include_str!(
        "../../yaga-core/tests/fixtures/codex-completed-summary.json"
    ))
    .unwrap();
    let mut doc = json!({"version":1,"number":125,"head_sha":"98f3e60764dda3342491a47ffb4d49a94c585972",
        "base_sha":"aca6706159ab00ce8c77793082119eaa8fc7dcf4","plan_digest":policy.digest(),
        "head_committed_at":"2026-12-04T21:00:00Z","issue_comments":[receipt,state]});
    let check = |doc: &Value, exit: i32, status: &str| {
        write_file(dir.path(), "snapshot.json", doc.to_string().as_bytes());
        let out = run(
            dir.path(),
            &[
                "pull-request",
                "review",
                "check",
                "--policy",
                "review.toml",
                "--file",
                "snapshot.json",
                "--format",
                "json",
            ],
        );
        assert_eq!(out.status.code(), Some(exit), "{}", stderr_str(&out));
        if exit != 2 {
            assert_eq!(stdout_json(&out)["status"], status);
        }
    };
    check(&doc, 0, "passed");
    doc["issue_comments"] = json!([receipt]);
    check(&doc, 1, "pending");
    doc["issue_comments"] = json!([receipt, state]);
    doc["issue_comments"][0]["body"] = json!(receipt["body"].as_str().unwrap().replace(
        "No security issues were found",
        "Security issues were found"
    ));
    check(&doc, 1, "failed");
    doc["issue_comments"] = json!([receipt, state]);
    doc["issue_comments"][0]["updated_at"] = json!("2026-12-04T22:13:00Z");
    check(&doc, 2, "");
    for status in ["completed", "running"] {
        doc["issue_comments"] = json!([receipt, state]);
        let old_receipt = receipt["body"]
            .as_str()
            .unwrap()
            .replace("98f3e60764", "aaaaaaaaaa");
        let negative = json!({"code_review":{"commit_sha":doc["head_sha"],"status":status,
            "has_any_findings":true,"has_unresolved_findings":true}});
        doc["issue_comments"][0]["body"] = json!(format!(
            "{old_receipt}\n\n<!-- codex-review-state:v1 {negative} -->"
        ));
        doc["issue_comments"][0]["created_at"] = json!("2026-12-04T22:14:00Z");
        doc["issue_comments"][0]["updated_at"] = json!("2026-12-04T22:14:00Z");
        check(&doc, 2, "");
    }
}
