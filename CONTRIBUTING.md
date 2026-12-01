# Contributing

YAGA is an extensible repository-policy CLI with a security-sensitive GitHub Action surface. Keep
changes focused, test-backed, and explicit about the public command, configuration, diagnostic, or
gate boundary they affect. The first local/CI policy is `commit check`; the retained write-capable
gate is `agent-review`.

## Development

GitHub Actions qualifies native changes on its platform runners. To reproduce those checks
locally, `uv run make native-ci` exercises the Cargo consumer, pure `yaga-core` build
(`--no-default-features`), installed wheel, standalone executable, and Action together. Use
`cargo test --locked -p yaga-core` and `cargo test --locked -p yaga-core --no-default-features`
for the library alone.

Python 3.12 or newer and [uv](https://docs.astral.sh/uv/) 0.12.7 or newer are required
for the development workflow. CI pins uv separately for reproducibility; contributors may use
newer uv releases. Use uv 0.13.0 or newer to download Python 3.15. CI tests Python 3.12
through 3.15 on Linux and Python 3.12 and 3.15 on Windows against a non-editable package
installation:

```bash
uv sync --group dev --python 3.12
uv run --python 3.12 make ci
```

The full gate also needs Git, GNU Make, Bash, a running Docker engine using Linux containers,
and the Typos CLI (`cargo install typos-cli --version 1.49.0 --locked`, matching CI).
On Windows, put Git for Windows' Bash on `PATH` before the Windows/WSL Bash launcher.
`uv sync` installs the Python development dependencies, not these external tools.

The full gate invokes
`yaga repo check --plan .yaga/checks/ci.toml --commit HEAD --revision HEAD`; that explicit
versioned plan selects the same providers, workflow paths, and committed-tree policies locally and
in CI, including the Docker-backed `workflow-lint` provider. The composite Action executes the trusted Rust binary for commit,
CLI-provider and gate modes. Its closed dispatcher preserves the tokenless commit boundary,
the exact provider allowlists and the six write-capable gate operations. Keep the thin
zero-dependency Python package under `src/yaga/` strictly limited to locating and executing the
bundled Rust `yaga` binary (`yaga.find_yaga_bin()`) and delegating `yaga self update` for
`uv tool` installations.

Declare new commands in the Rust CLI (`crates/yaga-cli`). Its help renderer reads Clap command
metadata and uses `fast-rich` for terminal layout. Keep CLI terminal presentation, help panels,
exit codes, wrapping, and color-precedence regression tests under `crates/yaga-cli/tests/`.

The package build gate (`scripts/check_build.py`) must execute the fresh wheel outside the
checkout: build the platform wheel and source archive, install the wheel with
`uv pip install --no-deps`, verify `importlib.metadata` contains only `yaga-cli` and
`yaga.find_yaga_bin()` resolves inside the installed environment, and execute both the `yaga`
console script and `python -m yaga` with project and Python environment leakage removed.

The source archive includes the top-level source paths listed under
`tool.hatch.build.targets.sdist` in `pyproject.toml`. Add any new distributable top-level
directory or file there. The release build check compares the inventory with Git when run from a
checkout. The extracted archive can rebuild wheels without Git metadata.

That strict build gate runs on Python 3.12. Installed workflow checks use the Rust YAML parser in
`crates/yaga-core/src/workflows/`; the zero-dependency Python wheel has no runtime dependencies.

The default `make ci` changed-path check covers only `HEAD^..HEAD`. To qualify a complete pull
request, use exact base/head SHAs that are already available in complete local history, and run
from the head checkout:

```bash
uv run yaga commit check --range '<base-sha>..<head-sha>'
uv run make ci CHANGE_RANGE='<base-sha>...<head-sha>'
```

The independent two-dot commit check selects branch-only commits; the three-dot changed-path
check compares the head against its unique merge base. Neither command fetches or infers a remote
branch. The range override does not change workflow, formatting, or test inputs: those still use
the current checkout. A final docs-only commit must not hide an earlier source change from the
complete PR check.

Zero-dependency wheel and packaging qualification runs on Linux, macOS, and Windows across the
supported Python matrix. Run the strict build and launcher checks locally with:

```bash
uv run --locked --python 3.12 python scripts/check_build.py
```

It builds a fresh wheel and source archive, installs the wheel with `--no-deps` outside the
checkout, checks installed provenance (`yaga-cli` only in `importlib.metadata` and
`yaga.find_yaga_bin()` inside the environment), and exercises the console script and
`python -m yaga`. The release workflow verifies all six platform wheels and standalone
executables (`scripts/release_wheels.py`) before allowing publication. See
[minimum runtime qualification](docs/minimum-runtime.md) for scope and retained evidence.

## Repository policies and GitHub Actions map

Every policy under `.yaga/` (plus `[tool.yaga.commit]` in `pyproject.toml`) runs on pull requests
through the root **YAGA Checks** composite Action (`uses: ./`), separated from internal Python
engineering and test-fixture jobs so status checks are immediately self-explanatory:

| Pull-request check job | Workflow | Role | Policies / scope exercised |
| --- | --- | --- | --- |
| `Commit Messages` | `.github/workflows/commit-policy.yml` | **Marketplace Action dogfooding** (`check: commit`, `pr-description`) | `[tool.yaga.commit]` in `pyproject.toml` (PR title + branch commits) and `.yaga/description-policy.toml` (PR body, rechecked on `edited`) |
| `YAGA Checks (branch, change, policy, repo)` | `.github/workflows/ci.yml` | **Marketplace Action dogfooding** (`check: branch`, `change`, `policy`, `repo`) | `.yaga/branch-policy.toml`, `.yaga/change-policy.toml`, versioned schema audit across `.yaga/` and `pyproject.toml`, and `.yaga/checks/ci.toml` (`commit`, `workflow`, `workflow-security`, `workflow-lint`, `mode`, `path`, `size`, `tree`) |
| `Publish Pull Request Review` | `.github/workflows/pr-review.yml` | **Marketplace Action dogfooding** (`check: pr-triage` then `pr-review`, trusted `pull_request_target` / `workflow_run`) | `.yaga/triage-policy.toml` posts admission findings and holds unacknowledged external changes; `.yaga/agent-review-policy.toml` waits for head-bound Codex review before formal publication. |
| `Lint, Package Build & Docs` | `.github/workflows/ci.yml` | **Repository engineering gate** | `ruff`, `ty`, `pre-commit` hook smoke, strict zero-dependency wheel/sdist build, and Zensical docs |
| `Rust CLI, tests, and wheel on ubuntu/windows` | `.github/workflows/ci.yml` | **Native product qualification** | Rustfmt, Clippy, workspace tests, independent Cargo consumer, installed platform wheel, standalone CLI, and packaging tests. Run locally with `uv run make native-ci`. |
| `macOS ARM64 Rust tests and wheel` | `.github/workflows/ci.yml` | **Native wheel qualification** | Runs Rust workspace tests and builds/qualifies the `py3-none-macosx_11_0_arm64` wheel on macOS. |
| `Python 3.12..3.15 wheel on ubuntu/windows` | `.github/workflows/ci.yml` | **Python launcher & packaging matrix** | Installs the zero-dependency wheel across Python versions and runs `pytest` |
| `CI Prerequisites` | `.github/workflows/ci.yml` | **Required branch-ruleset aggregator** | Requires `yaga-checks`, `lint-and-build`, `native`, `macos-wheel`, and `test` to all succeed so branch protection only needs `CI Prerequisites` + `Commit Messages` |
| `Action E2E Fixture (<scenario>)` | `.github/workflows/commit-adoption-qualification.yml` | **Synthetic Action fixture matrix** | Exercises `uses: ./` (`check: commit`) against disposable pass/fail/Dependabot test repositories |

Because GitHub blocks `pull_request_target` by default on public repositories (enforced December 2,
2026), repository Actions settings retain one active workflow-scoped event policy
(`restrict_action_events`) targeting `.github/workflows/pr-review.yml` with `allowed_events` set to
`["pull_request_target", "workflow_run"]` (no actor restrictions). Maintainers can inspect it under
**Settings -> Actions -> Policies** or via
`gh api 'repos/dariuszpanas/yaga/actions/policies?has_parents=true&per_page=100'`. Keep the policy
workflow path and complete `on` event list synchronized whenever `.github/workflows/pr-review.yml`
changes.

## CLI and commit policy contract

The public installed command groups are `branch`, `change`, `commit`, `config`, `github`, `mode`,
`path`, `policy`, `pull-request`, `repo`, `self`, `size`, `test`, `tree`, `workflow`, and `gate`.
Define commands in `crates/yaga-cli` and keep their policy logic directly callable from
`crates/yaga-core`. Commit parsing and configuration live in `crates/yaga-core/src/commits/`.
The GitHub event adapter lives in `crates/yaga-core/src/github_commit/`.
The Python package under `src/yaga/` is strictly a zero-dependency `uv`-style binary launcher
that locates and executes the bundled `yaga` Rust executable and delegates `yaga self update`
for `uv tool install yaga-cli` installations.

The native Action (`action.yml`) calls the standalone Rust dispatcher (`yaga __action ...`)
directly without Python.

Test planning lives under `crates/yaga-core/src/test_planning/`. Keep explicit policy parsing
separate from pure selection, reuse the bounded path matcher in `yaga_core::paths`, and keep
unit/integration tests in Rust (`crates/yaga-core` and `crates/yaga-cli/tests/`).
See the [command guide](docs/test-planning.md) and [design](docs/designs/test-planning.md).
`test policy check` requires one explicit file and no Git access. `test plan` requires policy,
profile, and exactly one explicit range or revision. A revision-only plan requires
a full profile. Collect range paths through `yaga_core::git::read_changed_paths` and keep Git
and environment access outside pure selection. Range plans
require complete history and exact endpoint/comparison/execution identities; revision plans need
their selected commit and tree only. Both reject graft overlays and never fetch. Preserve exact
policy-byte identity, optional binding SHA-256, canonical version-one plan digests, complete JSON
within 4 MiB, and at most 256 human reasons with exact omitted counts. Selective rules and profiles
may optionally target specific declared variants via `select-variants` and `always-variants`
(recording optional sorted nonempty `variants` on those `test.rule`/`test.always` reasons while
keeping whole-suite v1 plans byte-identical). Emit successful output on
stdout and bounded error envelopes on stderr, with exits 0/2 only. Planning never executes bindings
or claims tests passed. Keep both commands outside repository plans and the unified composite Action.

Keep executor handoff pure and library-callable. `yaga_core::test_planning::handoff::Registry` must
map the complete catalog
exactly once to fixed dispatch IDs, preserve every variant, satisfy declared capabilities, and
bind immutable executor-definition hashes. `create_handoff` requires a non-preview plan plus
independent expected policy/commit/tree identities; keep the version-one manifest/handoff shapes
and 4 MiB complete-output limit. No binding may become a command or credential source. Consumer
adapters own real capability checks, execution, cancellation, custom acceptance, and cleanup.
Keep shadow comparisons advisory and full shadow jobs isolated from required CI cancellation.
Do not claim measured savings or enable skips before actual observations, a documented adoption
threshold, and complete-result gating. See the [handoff guide](docs/test-planning-handoff.md).

Keep selection diagnostics pure and separate from the frozen plan/handoff/comparison documents.
Retain exact source and policy/registry/plan identities, distinguish selection breadth from the
reason for full mode, and expose paths bypassed by early full decisions. A missing baseline is
different from an explicitly empty selection. Strict offline decoding checks closed version-one
plan semantics and canonical digests; callers still own bounded JSON reads and duplicate-key
rejection. Complete diagnostic reports must fit within 4 MiB including the final newline.
Recorded reasons are not proof of dependency coverage, trusted origin, or runtime savings.

Keep version-one normalized test results and evaluation separate from frozen plan/handoff formats.
`test evaluate` requires explicit bounded plan/results files plus independent expected policy,
manifest, source, run, and aggregate-attempt identities. Keep the evaluator pure and validate every
selected variant and prerequisite; missing or non-passed work returns 1, malformed or mismatched
inputs return 2, and only complete passed obligations return 0. Bound complete JSON to 4 MiB and
diagnostics to 256 with exact omitted counts. Adapters own provenance, custom acceptance, cleanup,
and retry lineage; an artifact hash or green job alone cannot prove these. No execution, discovery,
Git access, provider API, required-CI changes, or selective activation belongs in evaluation.

Revision-bound Rust providers share `crates/yaga-core/src/git/`. Keep repository
and executable discovery, metadata and alternate-object-store boundaries, process execution,
environment isolation, time and output limits, object identity parsing, and complete-history checks
centralized there. Its hard wall-time boundary includes platform-native process-tree containment and
bounded cleanup after termination. Provider adapters pass only fixed Git subcommands and retain
their own revision grammar and output parsing. Every invocation must use the runtime's global
`--no-pager` and `--no-lazy-fetch` controls; do not add a provider-local subprocess path that
bypasses them. Read repository pointer and alternate metadata only as bounded regular files with
open-time type and identity revalidation; special files must fail closed before Git starts.

`commit check` accepts exactly one of a title, editor file, literal message, UTF-8 file,
standard input, Git commit, or Git range; with none it checks `HEAD`. Titles apply header and
spelling policy only. Explicit editor files use bounded Git comment stripping with user and
repository comment settings; literal files and historical messages are never stripped. Preserve full
messages, deterministic oldest-first range order,
hard message/config/output/count bounds, shell-free Git invocation, and explicit failure for missing
or shallow history. Git-backed commit and range selection reject legacy graft overlays before and
after reading parent metadata, and replacement refs remain disabled for every Git operation. Commit
messages and Git output are untrusted terminal input: sanitize and bound anything displayed. The
standalone CLI and installed Python entry point must emit UTF-8 on stdout and stderr.
Keep the subprocess regression for legacy console encodings.

Configuration is schema version 1 in `[tool.yaga]` plus `[tool.yaga.commit]`, or in the standalone
`.yaga.toml` root plus `[commit]`. Load exactly one nearest or explicit file, reject unknown keys and
wrong types, and do not silently merge policies. Stable diagnostic identifiers and JSON schema
fields are public pre-release interfaces; change them deliberately and test both text and JSON.
`scope-policy-by-type` is an empty-default schema-v1 mapping of safe type tokens to the closed
presence-policy values. Match override keys case-insensitively and let an override replace the
global `scope-policy` for both complete commits and header-only pull-request title checks; keep
`scope-case` and `allowed-scopes` independent when a scope is present. Bound the mapping at 128
entries, reject normalized duplicates and keys outside a configured `allowed-types`, and validate
allowed-scope reachability. Header-limit validation is deliberately a conservative structural
lower bound because Unicode case-fold equivalents may be shorter than configured spellings;
actual headers remain subject to every normal check. Preserve the existing `scope.required` and
`scope.forbidden` diagnostics.
`dependabot-pull-requests` is a schema-v1 enum with `check` as its default and `skip` as its only
opt-in alternative. Apply it only in the event-aware `github pull-request check` path and the fixed
read-only commit Action. Identify Dependabot from one strictly parsed PR author record with exact
`dependabot[bot]` login, `Bot` type, and a bounded positive ID; never from Git author/committer
metadata, a title, message, branch, actor, or footer. Complete event/context/checkout/config/range
validation before applying the stable `Dependabot pull request` skip reason. Narrow this already
eligible quality exemption per commit with bounded exact author/committer metadata compatibility.
`dependabot-require-github-signature` is a strict schema-v1 boolean defaulting to `true`; it affects
only this opt-in exemption. Require offline verification of each candidate's exact object bytes
against the pinned GitHub key using a trusted bounded `gpgv` process and private keyring. Missing
or failed verification, unsupported signatures, and resource exhaustion run normal checks.
An explicit `false` retains only the forgeable metadata filter. Check ordinary human additions
and human rebases, and check titles/proposed messages in mixed PRs. Require metadata for exactly
the previously selected SHA set, rejecting missing/duplicate records. Preserve that complete set
in reports. The shared GitHub key does not prove exclusive Dependabot identity. Do not fetch keys,
query live badges/revocation state, import REST/token code, or treat Signed-off-by as proof.
The explicit `skip-pull-request-authors` list remains a broad independent exemption, including for
human additions; do not generalize this option into Renovate/custom bot identity configuration.
Never use these exemptions to skip tests/security checks. Ordinary `commit check` and repository
plans keep checking, and every non-commit provider remains independent. Preserve frozen starter
bytes: omitted signature settings inherit the new default without rewriting existing starters.
`breaking-markers` is a schema-v1 enum with `either` as its default. `either` accepts a header `!`,
a recognized final `BREAKING CHANGE:` or `BREAKING-CHANGE:` footer, or both; `paired` requires both
markers or neither and reports `breaking.marker-pair` for exactly one. Apply marker pairing only to
complete commit messages: the pull-request title adapter deliberately uses the header-only checker.
`body-min-words` is a schema-v1 integer from zero through 100000 with a zero default. It counts only
Unicode-whitespace-delimited prose-body tokens containing a Unicode alphanumeric character;
recognized final footers and punctuation-only or emoji-only tokens are excluded. A nonzero value
does not require an absent optional body, and it is invalid when every reachable body policy
is forbidden. Per-type forbidden bodies do not receive additional minimum findings. Keep its
`body.word-count` diagnostic stable across text, JSON, and GitHub reports.
`body-policy-by-type` is an empty-default schema-v1 mapping with the same bounded, case-insensitive
type-key validation as scope overrides. It replaces body presence only; all other checks remain
independent. `body-max-length` is an optional 1-through-100000 total prose limit in the configured
length unit, excluding recognized final footers. Reject impossible length/word-minimum bounds,
preserve `body.length`, and keep all body policies out of title-only checks.
`required-footer-tokens` and `forbidden-footer-tokens` are schema-v1 presence policies for complete
commits only; pull-request titles remain header-only. Match exact tokens case-insensitively in both
`Token: value` and `Token #value` forms, allow repeats, and do not infer identity, DCO compliance,
or signature validity from `Signed-off-by`. Preserve the one-to-128-character ASCII token grammar,
the 128-entry combined limit, case-insensitive duplicate and overlap rejection, and the reserved
breaking-marker spellings.

Keep footer parsing source-located and bounded. The first valid token must start a content paragraph;
after that boundary, preserve the complete suffix as footer content, including blank lines in
multiline values, and recognize later token starts without requiring another blank line. Emit at
most one `footer.required` diagnostic for the first configured missing token and at most one
`footer.forbidden` diagnostic for the earliest forbidden occurrence, after existing body
diagnostics.

`config init` creates only a new standalone `.yaga.toml` with exclusive no-overwrite semantics. It
must refuse to shadow any effective discovered configuration, never edit `pyproject.toml`, and keep
its deterministic starter template round-trippable through the strict loader.

Pull-request description policy lives under `crates/yaga-core/src/descriptions/` and remains installed-only.
Require one explicit versioned policy and description source, plus an optional explicit template.
Keep the Markdown subset and checker pure; file/stdin/event loading, explicit current-PR fetching,
and bounded isolated Typos execution belong in adapters. File/stdin/event sources remain offline.
Only `--pr` invokes the installed authenticated `gh` CLI to read the current description. Require
a canonical HTTPS PR URL or a positive number plus `--repo [HOST/]OWNER/REPO`; reject mixed sources,
URL/repository ambiguity, and implicit checkout/environment selection. Use the shared shell-free
bounded process runtime with a 30-second timeout, 512 KiB stdout, and 64 KiB stderr; strictly parse
JSON and verify returned PR identity before checking its bounded body. Do not expose raw process
output or credentials. Support open, closed, and merged PRs without historical-description reads.
No Git history access, policy/template discovery, author exemptions, or writes belong in this
provider. Schema v1 controls prose word minimum, total character maximum,
heading level/length, whole-line placeholders, task completion, and optional spelling. Default
`heading-min-level` to 2 (strict integer 1 through 6) and `heading-max-length` to 120 (strict integer
1 through 256). Apply level/length/content checks to top-level ATX and Setext headings; Setext
paragraphs do not contribute prose words. Reject raw HTML `h1` through `h6` tags outside comments,
code, and escaped literal markup; this narrow rule does not sanitize or forbid other HTML.
Template headings must occur once in order with meaningful section content; hidden comments and
fenced code cannot satisfy it. Reject template/policy conflicts as configuration errors.
Keep fixed text hygiene checks code/comment/escape-aware: suspicious invisible Unicode characters,
prose tabs, high-confidence literal newline escapes, and unmatched backtick delimiters. Preserve
ordinary Unicode joining/emoji behavior and source byte-column locations. Reject unsupported
control characters and bare CR before normalization; accept LF and CRLF. Do not infer lost text,
rewrite descriptions, or claim complete Markdown rendering or HTML sanitization.
Preserve 64 KiB policy/body/template bounds, the 1 MiB event bound, 64 template headings, exact
finding counts with 256 stored diagnostics, schema-v1 reports, and exits 0/1/2. The GitHub body
adapter validates supported open-PR events without claiming authenticated identity or requiring
commit metadata. Keep both commands outside repository plans; the unified composite Action exposes
pull-request description checks only through explicit `check: pr-description` mode, isolated from
default `check: commit` and `check: gate`.
See [pull-request descriptions](docs/pull-request-descriptions.md) for the complete public contract.

Branch-name policy lives under `crates/yaga-core/src/branch/` and remains installed-only. `branch check`
requires one explicit versioned policy and one explicit short name; never inspect Git, infer the
current branch, discover policy, parse an event, normalize `refs/` or remote prefixes, or read an
environment variable in the domain layer. Keep schema v1 closed to an ordered list of one through
64 unique case-sensitive `allowed-patterns`, the bounded portable ASCII name grammar, component-
local `*`, and whole-component `**`. Names must pass syntax independently of wildcard admission.
Preserve first-match reporting, stable `branch.syntax` and `branch.allowed` findings, and exits `0`
for a match, `1` for findings, and `2` for input/policy errors. The 244-byte limit is a deliberate
YAGA portability boundary. CI adapters must select `github.head_ref` for pull requests or guarded
branch-only `github.ref_name` for pushes, copy it through an environment variable, and quote it as
one argument. The unified composite Action exposes branch checks only through explicit
`check: branch` mode, isolated from default `check: commit` and `check: gate`.

Changed-path coupling lives in `crates/yaga-core/src/paths/changes.rs` and remains installed-only. Require one
explicit versioned policy and one explicit two-dot or three-dot Git range; never infer staged,
working-tree, event, branch, or remote state. Keep schema v1 closed to named `when-any` plus
`require-any` rules and its literal/`*`/component-`**` POSIX pattern grammar. Do not add regex,
exclusions, includes, expressions, environment interpolation, or commands without a new reviewed
contract. Resolve both endpoints without fetching, require non-shallow history without legacy graft
overlays, choose exactly one merge base for three-dot comparison, disable
rename/external-diff/textconv behavior, override submodule-ignore configuration so gitlink changes
stay visible, and strictly parse bounded NUL-delimited UTF-8 paths. Treat every revision, Git
response, path, and rule value as untrusted.
Compile and cache each unique pattern once and preserve the shared 10,000,000-unit matcher-work
ceiling. Keep exits `0` for pass, `1` for coupling findings, and `2` for
policy/Git/operational failure. The unified composite Action exposes changed-path checks only
through explicit `check: change` mode, isolated from default `check: commit` and `check: gate`.

Committed-tree policy lives in `crates/yaga-core/src/paths/tree.rs` and remains installed-only. `tree check`
requires one explicit versioned policy and one explicit commit-ish; the CLI may default only the
repository path to `.`. Never infer `HEAD`, discover policy, fetch, parse an event, read tracked
content, inspect the worktree/index/untracked set, or recurse into a gitlink. Schema v1 requires exact
`required-paths` and anchored case-sensitive `forbidden-patterns`; either array may be empty but
their combined bounded total must not be. Reject any required path admitted by a forbidden pattern
as an impossible policy. Preserve canonical UTF-8 POSIX path validation, first-pattern attribution,
one shared 10,000,000-unit matcher-work ceiling, and stable `tree.required` and `tree.forbidden`
findings.

Resolve exactly one bounded non-option commit-ish and its tree using type-checked `rev-parse`, then
enumerate leaf paths with recursive, full-tree, name-only, NUL-delimited `ls-tree`. Keep the Git
executable absolute and outside the repository; use a minimal no-prompt/no-fetch/no-replacement
environment, shell-free bounded execution, strict identities and path records, a 30-second timeout,
a 64 MiB output cap, and 50,000-path limit. Pass global `--no-lazy-fetch` on every Git invocation so
unsupported older clients and missing promised objects fail closed. Validate Git against the
outermost enclosing repository boundary even when the requested directory is a worktree
subdirectory, and resolve bounded `.git` files, linked-worktree `commondir`, and external object
directories plus cycle-safe local alternate chains into that trust boundary; allow at most 128
object directories. Reject legacy graft overlays before revision resolution and recheck after tree
enumeration. Shallow history is valid when the selected objects are present. The policy path is a
runtime input and carries no provenance claim. Bound JSON/text/GitHub diagnostics without
weakening exact aggregate counts, and keep this provider outside frozen repository-plan v1
(supported in `plan-version = 2` and in the unified composite Action via `check: tree` or
`check: repo`).

Committed blob-size policy lives in `crates/yaga-core/src/paths/sizes.rs` and remains installed-only. `size check`
requires one explicit versioned policy and one explicit commit-ish; only `--repo` may default to
`.`. Never infer `HEAD`, discover policy, fetch, parse events, read the worktree/index/untracked
set, or recurse into gitlinks. Schema v1 requires a nonnegative default blob limit, permits one
optional total limit, and accepts up to 128 ordered first-match `[[path-limits]]` overrides. Preserve canonical
anchored case-sensitive literal/component-`*`/whole-component-`**` matching, one shared
10,000,000-unit work ceiling, a 2^53 - 1 portable-integer ceiling for every emitted byte count, and
stable `size.blob` then `size.total` diagnostic order.

Resolve exactly one commit and tree, then enumerate recursive full-tree object metadata with the
shared bounded Git runtime. Count regular, executable, and symlink blob bytes; exclude validated
gitlinks; count duplicate blob identities once per path; and treat Git LFS pointers as ordinary
stored blobs. Keep strict mode/type/identity/size/path parsing, 50,000-entry and 64 MiB output caps,
and shallow-checkout support only when selected objects are present. Reject legacy graft overlays
before revision resolution and recheck after blob enumeration. Bound displayed findings while
retaining exact totals, and keep the provider outside frozen repository-plan v1 (supported in
`plan-version = 2` and in the unified composite Action via `check: size` or `check: repo`).

Committed-path portability policy lives in `crates/yaga-core/src/paths/portability.rs` and remains installed-only.
`path check` requires one explicit versioned policy and one explicit commit-ish; only `--repo` may
default to `.`. Never infer `HEAD`, discover policy, fetch, parse events, read tracked content, or
inspect the worktree, index, or untracked set. Schema v1 selects exactly one frozen
`windows-compatible-v1` profile or a unique nonempty exact rule list. Keep the closed
`windows-characters`, `windows-trailing`, `windows-reserved`, and `ascii-case-collision` rules and
their stable diagnostic codes. The case rule is deliberately ASCII-only and must catch both leaf
aliases and file-versus-directory prefix aliases without treating harmless directory-casing
variants as findings. Do not add ignore patterns, Unicode normalization, host-dependent checks, or
claims of universal Windows compatibility without a new policy version.

Resolve exactly one commit and tree through the shared bounded Git runtime, then enumerate every
leaf name with recursive full-tree NUL-delimited `ls-tree`. Preserve characters that the lexical
policy is meant to diagnose; reject malformed UTF-8, absolute or structurally invalid paths,
duplicate leaves, and inconsistent leaf topology. Regular and executable files, symlinks, and
gitlinks are all named leaves, and gitlinks are never traversed. Preserve the 4,096-byte,
64-component, 50,000-entry, 64 MiB, 30-second, and shared 10,000,000-work-unit ceilings. Store at
most the first 256 canonical diagnostics while keeping exact totals and per-code counts. Reject
legacy graft overlays before revision resolution and recheck after enumeration; shallow history is
allowed when the selected objects exist. Keep this provider outside frozen repository-plan v1
(supported in `plan-version = 2` and in the unified composite Action via `check: path` or
`check: repo`).

Committed entry-mode policy lives in `crates/yaga-core/src/paths/modes.rs` and remains installed-only. `mode check`
requires one explicit versioned policy and one explicit commit-ish; only `--repo` may default to
`.`. Never infer `HEAD`, discover policy, fetch, parse events, read the worktree/index/untracked
set, inspect tracked content or symlink targets, or recurse into gitlinks. Schema v1 requires one
nonempty unique `default-allowed-modes` list and accepts at most 128 ordered `path-overrides`.
Override patterns are unique and case-sensitive, use the canonical anchored
literal/component-`*`/whole-component-`**` grammar, and replace the default at the first match.
Every override carries a nonempty unique mode list. Keep the closed canonical names `regular`
(`100644`), `executable` (`100755`), `symlink` (`120000`), and `gitlink` (`160000`), one shared
10,000,000-unit matcher-work ceiling, and stable `mode.disallowed` diagnostics.

Resolve exactly one commit and tree through the shared bounded Git runtime, then enumerate
recursive full-tree mode, type, object-ID, and path metadata with NUL-delimited `ls-tree` output.
Validate every closed mode/type pair, preserve structurally valid names that `path check` may
diagnose, and reject malformed UTF-8, absolute or structurally invalid paths, duplicate leaves,
and inconsistent topology. Preserve the 4,096-byte, 64-component, 50,000-entry, 64 MiB,
30-second, and 256-stored-diagnostic boundaries. Reject legacy graft overlays before revision
resolution and recheck after enumeration; shallow history is allowed when the selected objects
exist. A permitted mode says nothing about shebangs, file content, ACLs, ownership, symlink-target
safety, `.gitmodules` consistency, submodule provenance, or object availability. Keep this
provider outside frozen repository-plan v1 (supported in `plan-version = 2` and in the unified
composite Action via `check: mode` or `check: repo`).

Workflow reference policy lives under `crates/yaga-core/src/workflows/`. Its bounded YAML
event parser preserves mapping pairs, source marks, and duplicate keys. Bound files, bytes, documents,
nodes, depth, anchors, aliases, scalar sizes, expanded visits,
references, diagnostics, and displayed values. Keep immutable-reference checking separate from
actionlint and isolated from default `check: commit` and `check: gate` in the unified composite
Action (available via `check: workflow` or `check: repo`). Treat `$/` local
references as commit-bound; `./` is a compatibility path whose integrity depends on the caller's
trusted checkout and must not imply an immutable-reference guarantee. Apply the same literal
lowercase SHA-256 digest policy to Docker Actions, job-container images, and service-container
images. Preserve GitHub's exact quoted-empty service-image disable case, but reject dynamic image
expressions instead of approximating the Actions expression language.

`workflow security` checks immutable, source-located facts from that same bounded parse.
Keep `recommended-v1` frozen to its documented permission,
`write-all`, named-secret, and privileged-checkout rules, and keep it as the no-option default.
`recommended-v2` is the explicit opt-in superset that also requires direct runner-resolved
`actions/checkout` steps to set one literal `with.persist-credentials: false`; it does not inspect
wrapper Actions. Match the runner's slash and backslash path segmentation conservatively, and fail
closed on non-scalar, non-ASCII, duplicate, or runner-environment-colliding input evidence and on
unsupported scalar tags.
`recommended-v3` is the explicit opt-in superset of v2 that adds
`permissions.pull_request_write`. Whenever any `pull_request` trigger is present, reject exact
`pull-requests: write` and `statuses: write` values at workflow and job scope. Mixed-event
workflows and conditionally guarded writer jobs still fail; split the writer into a trusted
`pull_request_target` or `workflow_run` publisher. Those trusted triggers remain allowed by this
rule when `pull_request` is absent, subject to all other profile rules. Keep the rule deliberately
narrow: it does not cover other scopes, alternate tokens, reusable-workflow permission inheritance,
or expressions.
Future defaults require another versioned profile. Exact custom rules are closed, unique, and
canonical.
Do not duplicate actionlint's script injection or schema checks, infer arbitrary job permissions,
expose raw facts, or mix this provider into default `check: commit` or `check: gate` (available
via `check: workflow-security` or `check: repo`).
The privileged-checkout rule deliberately rejects dynamic `ref` or `repository` expressions and
any non-false `allow-unsafe-pr-checkout` value instead of approximating GitHub's expression parser.
The persisted-credentials rule likewise rejects missing, dynamic, non-scalar, or ambiguous inputs
instead of approximating checkout or expression behavior.

`workflow lint` shares `workflow check`'s default and explicit path-selection contract, but it is an
installed-only adapter around the fixed
`rhysd/actionlint@sha256:b1934ee5f1c509618f2508e6eb47ee0d3520686341fec936f3b79331f9315667`
container. Keep its digest and hardening flags fixed: invoke
Docker without a shell or host mount. Build only a bounded deterministic synthetic repository:
selected workflows, transitively called local reusable workflows, at most one native
`.github/actionlint.yaml` or `.yml`, and actionlint's chosen local Action manifest (`action.yaml`
before `action.yml`). Stage zero-byte file or empty-directory presence entries, never source
content, for the runtime paths that native Action metadata checks with `stat`.

Stream that archive through a stopped staging container into a private labeled volume. Mount the
volume read-only for linting; keep the container root read-only, disable networking and logging,
drop capabilities, forbid privilege escalation, and fix CPU, memory, swap, and PID ceilings. Keep
valid `$/` compatibility translation source-marked, length-preserving, and private to the snapshot;
never heuristically replace matching text elsewhere. Bound support-file reads, path depth, archive
entries and bytes, process trees, time, stdout, stderr, diagnostics, and decoded JSON. Strictly parse
the closed actionlint result, while accepting only its documented optional diagnostic fields.
Force-remove and verify labeled containers and the private volume on every catchable terminal path;
an uncertain late Docker create or unconfirmed cleanup is an operational failure. Preserve exits `0`
for success, `1` for lint findings, and `2` for operational failure. Keep the lint command isolated
from default `check: commit` and `check: gate` in the unified composite Action (available via
`check: workflow-lint` or `check: repo`).

The installed `repo check` aggregate lives in `crates/yaga-cli/src/repo.rs` (and
`crates/yaga-cli/src/repo/`). It requires an
explicit, unique provider list closed to `commit`, `workflow`, `workflow-security`,
`workflow-lint`, `mode`, `path`, `size`, and `tree`; never add an implicit `all` path that changes
when a provider is introduced. Execute in that canonical order, load workflow inputs once, share
one bounded composition between the pure workflow providers, keep provider reports separate, and
continue independent providers after expected operational errors. A pure parse error belongs to
the selected pure providers but must not suppress independent actionlint. For one or more
committed-tree providers, require one exact runtime `--revision`, resolve its commit/tree identity
once, and retain each provider's independent enumeration and parsing contract. Never infer `HEAD`
or reuse the commit provider source as that revision. Preserve one global GitHub annotation budget
and exits `0` for all passed, `1` for findings only, and `2` when any provider errors. Provider-
specific arguments must fail when their provider is absent. The aggregate is exposed in the unified
composite Action only via `check: repo` and does not replace the event-bound default `check: commit`
mode.

Repository check plans are explicit saved provider selections, never implicit configuration. Keep
their TOML schema versioned, closed, portable, and strictly bounded; reject unknown keys and
versions, unsafe paths, duplicate values, and inconsistent provider arguments. Plan v1 remains
frozen to the original four providers, workflow paths, and workflow-security selection. Plan v2
adds the committed-tree providers plus one exact repository-relative policy path per selected
provider. Keep repository, commit configuration, commit/range selection, committed-tree revision,
and output format as runtime CLI options. Do not add includes, discovery, environment
interpolation, expressions, commands, or secret fields. Resolve every plan path only under the
runtime repository, never relative to the plan file, and reject policy paths that resolve outside
it through a symlink or junction. A pull-request-controlled plan remains an unprivileged quality
policy, not a security authority.

The pre-commit provider manifest exposes exactly one `commit-msg` hook. Keep it as a direct
`language: python` adapter to `yaga commit check --file`; do not add shell indirection, filename
filters, duplicated policy arguments, or extra dependencies. Validate the manifest and exercise a
real `pre-commit try-repo` installation when changing the hook or package metadata. Local hooks are
bypassable and cannot determine merge parent count, so they complement rather than replace CI range
checks.

The root Action stages a native binary in a private runner temporary directory. Verify the
release manifest against the pin in the trusted Action snapshot. Build unpublished sources
only from the selected Action, with isolated Cargo state and the locked dependency graph. A
privileged local checkout must match the runner's trusted default-branch SHA. Include time spent
in setup in the gate deadline. Keep tokens out of setup, argv, diagnostics and output.

Default `check: commit` runs the native event-bound checker without credentials. Installed CLI
modes reject unused inputs before launching the verified executable from the consumer workspace.
Only live PR modes receive `GH_TOKEN`. Gate operations use their own closed native dispatcher.
The zero-dependency Python package under `src/yaga/` delegates directly to the bundled Rust
executable.

## Action contract

The public inputs are exactly `check`, `trusted-config`, `policy`, `template`, `file`, `pr`,
`repo`, `wait-seconds`, `submit-review`, `triage-policy`, `publish-comment`, `branch`, `range`, `revision`, `commit`, `config`,
`plan`, `checks`, `workflow-paths`, `workflow-security-profile`, `workflow-security-rules`,
`mode-policy`, `path-policy`, `size-policy`, `tree-policy`, `github-token`, `gate`, `operation`,
`prerequisite-workflow`, `lifecycle-workflow`, `owner-id`, `approval-marker`, `request-timeout`,
`job-timeout-minutes`, and `agent-review-policy-file`. The last input defaults to empty; nonempty values are deliberately
rejected before API access because this fixed GitHub adapter cannot execute named lenses or bind
their outcomes to a policy digest. Provider-neutral `gate agent-review policy` commands remain
available to external adapters.
`operation` is closed to `invalidate`, `prepare`, `authorize`, `observe`, `request`, and `finalize`.
Only `prepare` emits the closed `route` capability and `pull_request_number` used by the template;
its routes are `skip`, `done`, `observe`, `owner`, `external`, and `approved`. Candidate identity
never crosses a job output.

YAGA is pre-release; remove obsolete interfaces rather than adding compatibility shims. Provider
identity, status names, polling cadence, and marker grammar are fixed policy rather than caller
inputs. Add a future gate as a separate package with its own closed evidence grammar.

## Consumer trust split

- The `pull_request_target` invalidator's native `Review Policy Boundary` check must be required.
  It verifies exact live state and status capacity, then writes pending for `Agent Review` and
  `CI Gate`. It excludes `closed`, executes no PR code, and posts no comment. Ordinary title/body
  edits instead use the non-required native name `Review Policy Metadata`.
- PR-controlled CI remains unprivileged and ends at `CI Prerequisites`. Its exact bounded run-name
  is `YAGA CI <action> for #<pull-request> at base <full-base-SHA>`, and its pull-request triggers
  are `opened`, `synchronize`, `reopened`, and `ready_for_review`. This PR-controlled result is an
  untrusted quota-saving prerequisite/heuristic, not a security authority.
- The `workflow_run` publisher accepts authenticated completions from both `CI` and
  `YAGA Review Policy`, then resolves the exact current CI/lifecycle pair. It uses no upstream
  artifact or cache. A CI-first `prepare` waits at most two minutes for lifecycle publication, and
  a later lifecycle completion is a second reconcile wake. The later completion is elected before
  any write, with CI winning an exact timestamp tie. Failed CI never requests Codex.
- `prepare` may observe only evidence following an exact current-boundary YAGA request and cannot
  comment. `request-owner` is direct.
  `authorize-external` uses the literal protected environment and records a non-triggering approval
  marker. The separately serialized `request-external` worker consumes that capability and never
  cancels an in-flight request. `observe` never comments. `finalize` independently revalidates
  source CI, live identity, authorization, Codex evidence, and status lineage.
- Every job invokes the pinned action as its sole step with the narrow permissions in `examples/`.

Consumers provide the immutable owner ID through required repository variable
`YAGA_AGENT_OWNER_ID`. Precreate `agent-review-approval` with that owner as the sole required
reviewer, prevent self-review, disable administrator bypass, store no secrets, and add environment
variable `YAGA_AGENT_APPROVAL_MARKER=agent-review-approval:v1`. Required-reviewer protection is
plan-limited: verify the public-repository supported plan or private/internal Enterprise scope and
canary the wait before enabling it. Disable Codex automatic reviews before enabling the v2
publisher, then prove the owner request and protected-external approval plus request paths before
admitting normal contributor traffic.
The environment controls only YAGA: a direct human/app agent-review request can still consume
provider quota. Visible unsolicited activity fails closed without a second YAGA request, but a
direct request can still race the final read/POST interval and create temporal ambiguity.

The publisher admits `pull_request` completions only from `.github/workflows/ci.yml` and
`pull_request_target` completions only from `.github/workflows/review-policy.yml`. That admits the
lifecycle wake associated with the default branch while post-merge `push` completions skip every
publisher job before YAGA runs. It also permits a fork head branch named `main`. There are no
schedule, issue-comment, review, merge-queue, or close triggers. A metadata-only edit has a unique
concurrency group and cannot cancel an active boundary. Consumers with another default branch need
to replace only `branches: [main]` in the lifecycle workflow. Keep the `CI` and `YAGA Review Policy`
display names in the publisher trigger synchronized with their authenticated paths.

## Design rules

- Treat event payloads, API responses, comments, reviews, reactions, statuses, and workflow runs as
  untrusted until every required field is parsed and bounded.
- Rely on the required native lifecycle check while validating live state and capacity before
  lifecycle pending writes. Before comments and terminal statuses, revalidate exact current CI,
  default branch, open/ready PR, head/base, unique ownership, lifecycle provenance, authorization,
  exact evidence capability, and latest status lease.
- Accept only exact connector identities and closed outcome grammars. Every eyes reaction and
  outcome, including on `opened`, requires the exact current-boundary Actions-owned YAGA request and
  a strictly later timestamp. `observe` is available only for that already-posted request. Visible
  unsolicited activity fails closed without a duplicate request. A PR-body reaction has no commit
  or base identity, and reviewed-commit evidence does not identify its triggering comment, so the
  request marker provides temporal correlation rather than a native provider binding. Require
  trusted successful status lineage for every older YAGA request before newer evidence or a request;
  a head changed while review is unresolved requires a fresh PR. Do not enable this beta action
  where automatic reviews were not disabled and drained or another review trigger can overlap YAGA.
- External authors require a YAGA request created after environment approval. Approval never reuses
  unsolicited evidence. Immediately before posting, revalidate and re-read the request and
  admissible evidence. The final read/POST interval is not atomic. CI reruns reuse one
  lifecycle-bound request.
- Ordinary metadata edits are no-ops; base edits and drafts revoke inherited success. Closure has
  no publisher trigger, while a post-merge `push` completion skips every publisher job before YAGA
  runs. An already-running job can still race its final live read with a comment or status POST, so
  a marked request/status can land after close and the request can consume quota. Treat this as a
  bounded residual, not a zero-post-close guarantee.
- Fail closed on malformed, incomplete, ambiguous, stale, displaced, or over-budget state. Shared
  heads require distinct commits. A comments, reviews, or reactions page with 100 records requires a
  new PR, as does more than eight older YAGA request boundaries; reaching the status-history ceiling
  requires a new commit.
- Bound request counts, pagination, bodies, event files, descriptions, polling, and all
  attacker-controlled strings. Never log the token or place it in arguments/outputs.
- Reserve `Agent Review` and `CI Gate` for classic statuses. Audit all `statuses: write` and
  `pull-requests: write` workflows because the beta uses the shared Actions identity.

Strict up-to-date `Review Policy Boundary`, `CI Prerequisites`, `Agent Review`, and `CI Gate`
requirements plus required conversation resolution are consumer prerequisites. Merge queues are
unsupported. Merge security also relies on `Maintainer Approval` and audited status/comment writers;
the protected environment and owner ID secure quota authorization. This beta assumes GitHub
delivers every configured lifecycle event, because there is no scheduled repair for a missed
same-head transition.

## Testing and pull requests

Add parser/checker tests for every new commit rule, strict configuration tests for every key,
shell-free Git integration tests for selection behavior, and CLI integration tests under
`crates/yaga-cli/tests/` for command output, terminal formatting, and exits. Verify the Rust
workspace with `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`,
`cargo test --workspace --locked`, and `cargo test -p yaga-core --no-default-features --locked`.
Python tests under `tests/` (such as `tests/test_launcher.py`) cover the thin zero-dependency
wheel launcher, packaging/release scripts, standalone installers, docs links, and Action fixtures.

Keep native gate policy solely in `crates/yaga-core/src/agent_review/github/`. Add focused tests
for success, failed CI, direct/protected routing, unsolicited
external outcomes, exact request idempotency, malformed/incomplete APIs, deadline reserves,
draft/ready/base/close races, same-head ambiguity, run supersession, status lineage, and
case-insensitive collisions. Repository-contract tests pin public inputs, outputs, permissions,
triggers, fixed environment names, action SHA, and absence of legacy writers.

Run `uv run make ci` before every push. Use Conventional Commit subjects. Preserve behavior,
motivation, security boundary, failure mode, migration impact, and validation in the retained commit
and PR. Fold review fixes and CI repairs into the logical commit they correct.

Keep `pull-request-message` closed to `title-only` (default) and `title-and-body`. The opt-in
GitHub event check composes literal title, blank line, and bounded UTF-8 body; null/missing bodies
are empty. Preserve the independent title result, optional schema-v1 `proposed_message` result,
full policy and spelling checks, body-edit wakes, and pre-exemption event/range validation.
Do not infer merge settings or claim the proposed text is the final merged commit.

Keep config starter names frozen and the no-option recommended-v1 bytes unchanged. New starters
must pass the normal loader and preserve atomic no-overwrite publication, race checks, and dry-run
cleanup. Type explanations must share override resolution with validation, remain bounded and
sanitized, and never imply that list membership alone proves a message valid.

Keep required-issue-prefixes and footer-values empty by default and full-message-only. References
are bounded standalone prefix-plus-positive-ASCII-ID tokens, never unrestricted regexes or network
lookups. Footer values reuse the parser's final suffix and token boundaries, check every occurrence,
trim outer whitespace, compare values exactly, and emit at most one footer.value finding per token.
Presence remains separate. Preserve configuration bounds and reject forbidden/breaking token
constraints; neither reference syntax nor footer labels prove external state or identity.

Keep warning-rules empty by default and closed to the documented configurable diagnostic codes.
Never demote syntax/resource/merge-selection failures or operational errors. Commit reports always use
schema v1 with explicit diagnostic severity and warning_count, including clean, empty, and skipped
results. Diagnostic identity/order is stable, warning-only targets pass, and warning_count counts findings,
not targets. Preserve severity through spelling, PR checks, and aggregate repository annotations;
repository/error/config/quality envelopes retain their independent existing schema contracts.

Keep message-format explicit and default conventional. Plain headers use a separate parser with no
invented type/scope/breaking marker, sharing only content/footer parsing and applicable policy.
Reject conventional-only config and warnings in plain mode. Message templates must remain stdout-only
and deliberately incomplete, with explicit conventional components, no invented description or
footer values, and an explicit supported editor comment character. Validate component input before
ignored-header policy can bypass it; never modify Git configuration or commit history.
