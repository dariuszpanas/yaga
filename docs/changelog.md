# Changelog

## [Unreleased]

## [0.7.3] - 2026-12-23

### Fixed

- Handle transient unbound Codex error comments in `pull-request review check` and the
  `pr-review` Action so a single `Codex Review: Something went wrong.` outage comment no
  longer permanently fails the pull request after a clean current-head review completes.
  Unedited comments beginning with `Codex Review: Something went wrong.` or
  `Agent Review: Something went wrong.` (without finding, security-receipt, clean, or
  review-state markers) now report inactive `pending` (`was unable to review`) until a
  strictly newer head-bound review, summary, or check-run completes cleanly, while mixed
  error/finding/clean comment bodies and same-second completion ties fail closed.
- Apply the `stale_time` older-commit boundary to unbound bot issue comments even when
  `head_committed_at` is unset (as in live `--pr` snapshots, which intentionally avoid
  forgeable Git commit timestamps), using `max(created_at, updated_at)` for non-clean
  comments so post-boundary edits adding findings are never discarded as stale while
  keeping `created_at` for clean comments.

## [0.7.2] - 2026-12-07

### Fixed

- Raise bounded `gh` stdout limits for paginated pull-request review and triage collection pages
  (`8 MiB` for reviews, issue comments, commit check runs, and closed-PR candidate pages alongside
  file lists; `32 MiB` for inline `/pulls/{n}/comments` pages whose wire `diff_hunk` fields are
  discarded immediately during normalization), keeping `512 KiB` for single-object metadata,
  reactions, descriptions, and writes. Propagate the same per-endpoint limits through shared
  `triage::collect_for_review` revalidation for `--submit-review`.

## [0.7.1] - 2026-12-04

### Fixed

- Treat the authenticated, unedited Codex clean security receipt as informational in
  `pull-request review check` and the `pr-review` Action. The receipt no longer rejects a
  current-head clean review, but cannot approve on its own or clear existing findings.
  Unknown, malformed, edited, or unauthenticated receipts retain fail-closed behavior.
  Mixed receipt/state comments are rejected before commit filtering to preserve newer
  negative or pending review evidence.

### Changed

- Document the public-repository GitHub Actions event policy (`restrict_action_events`)
  prerequisite for workflows that intentionally trigger on `pull_request_target` (`trusted-config`,
  `pr-triage`/`pr-review`, and `review-policy.yml`) across `docs/github-actions.md`,
  `docs/github-review-adapter.md`, `docs/ci-adoption.md`, and `CONTRIBUTING.md`.

## [0.7.0] - 2026-11-28

### Added

- Add an optional default `process` Cargo feature in `yaga-core` so pure in-memory Rust consumers
  can depend on `yaga-core = { default-features = false }` without compiling filesystem,
  subprocess, or OS-FFI crates (`git`, `gh`, `actionlint`, `typos`, `tempfile`, `libc`, `rustix`,
  `win32job`, `windows-sys`). Default `yaga-core` behavior is unchanged.

- Add pure byte-slice policy classification and auditing helpers (`policies::classify_bytes`,
  `policies::audit_bytes`, `policies::audit_entries`) and re-export `policies::AuditEntry` (plus
  keep `policies::render_starter` available without `process`) so callers can validate in-memory
  policy bytes with the same schema and byte-limit checks as `audit_policies`.

- Derive or implement `serde::Serialize` consistently across pure evaluator report and diagnostic
  types in `yaga-core` (`branch::BranchReport`, `descriptions::Report`, `paths::changes`,
  `paths::modes`, `paths::portability`, `paths::records`, `paths::sizes`, `paths::tree`,
  `policies::AuditEntry`, `policies::AuditReport`, `repository::Provider`, and `workflows`).

- Add `RepositoryPlan::relative_policy_paths()` and `RepositoryPlan::relative_workflow_paths()`
  in `yaga-core::repository` to validate and return canonical POSIX repository-relative paths
  without touching the local filesystem.

- Support optional per-variant targeting in `test-policy.toml` (`test-policy-version = 1`) via
  `select-variants` on `[[rules]]` and `always-variants` on `[profiles.<name>]`. Rules union
  targeted variants deterministically, whole-suite selection and `full` mode/fallback expand to
  all declared variants, suite-level `needs` prerequisites retain all declared variants, and
  `test evaluate` / `create_handoff` enforce exact selected cells while keeping existing v1 plans
  byte-identical. See [Test planning](test-planning.md).

### Security

- Disable `aws-sdk-bedrockruntime`'s legacy `rustls` default feature in `yaga-core` (`quality-bedrock`)
  and use `default-https-client` (`hyper` 1.x + `rustls` 0.23) exclusively, removing legacy
  `rustls 0.21` and `rustls-webpki 0.101` from `Cargo.lock`.

- Resolve `typos` through `git::external_executable` so relative `PATH` entries and repository-local
  executables are rejected consistently with `git`, `gh`, `docker`, and `cargo`, and enforce
  nonblocking regular-file guards (`read_regular_prefix`) on explicit commit, branch, repository
  plan, and Agent review policy files.

### Fixed

- Fix CLI usage errors for short value-taking flags missing arguments (`-m`, `-F`, `-c`, `-r`),
  missing arguments followed by another flag, and float/non-integer flag parse failures (such as
  `commit quality --threshold`).

- Resolve symlinks and `~` home paths consistently for `pull-request triage check --file`,
  `test evaluate` JSON inputs, `review::Snapshot::load`, and native `yaga self update` receipts.

- Include `diagnostics_omitted` for `size` and `tree` providers in `repo check --format github`
  omitted-diagnostic summaries, report `pull-request triage` context in triage `gh` transport errors,
  and append newer-schema upgrade hints for `TestPolicy` and `TriagePolicy`.

- Validate Bedrock Converse `stop_reason` (`end_turn` / `stop_sequence`) and skip reasoning content
  blocks before reading the decision text; tolerate small backward wall-clock skew in `__action gate`
  setup timing and align `gate` operational/input errors to exit code `2`.

- Gate `commits::global_config_path()` under `#[cfg(feature = "process")]`, fix ISO-8601 timezone
  offset bounds and `+00:00.5` fractional offsets, honor `--` in shell completion, render short flags
  in dynamic help tables, treat empty `NO_COLOR=""` consistently in `policy init`, refresh `self
  update` help/error wording, and resolve Cargo's `redundant_homepage` warning in `yaga-cli`.

- Retry transient macOS (XNU) `P_LEXIT` `EPERM` errors in `Contained::terminate` within the bounded
  `1s` cleanup deadline while keeping persistent permission errors fail-closed.

- Publish multi-platform `manylinux2014`, `manylinux_2_17`, and `musllinux_1_1` tags on Linux
  static-musl Python wheels so Alpine/musl environments install prebuilt wheels directly, preserve
  canonical `yaga(.exe)` launcher names in source-built wheels, harden `install.ps1` PATH/temporary
  directory handling, and validate crate READMEs and bundled assets in CI and release checks.

## [0.6.0] - 2026-11-24

### Added

- Publish the standalone `yaga-cli` CLI (`cargo install --locked yaga-cli`) and the `yaga-core`
  Rust library crate to crates.io so teams can install YAGA with Cargo or embed YAGA's policy
  engines directly in Rust projects without Python. See [Get started](getting-started.md).

- Add checksum-verified standalone installers (`install.sh` and `install.ps1`) for Linux
  (`x86_64` and `aarch64` static musl), macOS (`x86_64` and `arm64`), and Windows (`x86_64` and
  `aarch64`) with `yaga-native-sha256.txt` manifest verification, ownership receipts, and native
  `yaga self update`. Native installations run without Python; the Python tool installation
  remains available.

- Add bounded `pull-request triage check` and root Action `check: pr-triage` with explicit
  versioned trust policy, immutable author/repository classification, sensitive-path and exact
  recent merged-tree findings, and optional idempotent comment publication. External admission
  requires a configured maintainer's current-head approval with an explicit acknowledgment of
  the exact head/base/repository/PR/policy boundary. See [Pull-request trust triage](pull-request-triage.md).

- Add a source-free pinned native GitHub Action distribution workflow (`Stage pinned native Action`)
  and `scripts/action-runtime.cjs` staging all six verified platform executables with
  `manifest.sha256` and qualifying every target on matching runners. See
  [GitHub Actions](github-actions.md#native-distribution).

### Changed

- Rewrite YAGA end-to-end in Rust (`crates/yaga-core` and `crates/yaga-cli`) while preserving
  the framed CLI help panels, options tables, color precedence (`NO_COLOR` and `FORCE_COLOR`),
  stable exit codes (`0` pass, `1` finding, `2` operational error), versioned JSON schemas, plain
  text reports, and escaped GitHub workflow annotations across all commands.

- Replace the Python policy engine and PyO3 extension with a zero-dependency `uv`-style
  `py3-none-<platform>` Python launcher (`dependencies = []`) that bundles the standalone Rust
  `yaga` executable for all six release targets (`uv tool install yaga-cli`, `pipx`, and `pip`).

- Run the unified root GitHub Action (`action.yml`) directly through the standalone Rust binary
  across `commit`, CLI checks, and `gate` modes without requiring Python or `uv`.

- `commit quality` now requires an explicitly chosen API provider. Use OpenAI, Anthropic,
  Gemini, Amazon Bedrock, or a user-managed OpenAI-compatible server such as Ollama.
  The CLI and Python distributions retire bundled local model inference. Existing
  quality settings remain readable for ordinary policy checks. See
  [the migration guide](commit-quality.md#configuration-and-migration).

- Automatic positive `pr-review` submission now requires explicit trusted `triage-policy`.
  Read-only review checks and negative-only publication remain compatible. The trusted dogfood
  publisher posts triage first and stops on hold; this does not revoke existing reviews or
  provide an authoritative current-head merge status.

- Raise pull-request triage limits (`3,000` files, `160` requests, `8 MiB` snapshot/report, and
  `8 MiB` `/pulls/{n}/files` `gh` stdout budget) and repository committed-size bounds so large
  refactoring pull requests evaluate cleanly.

### Removed

- Remove internal Python policy modules (`yaga.*`), the PyO3 extension (`crates/yaga-python`),
  and third-party Python runtime dependencies (`typer`, `rich`, `pydantic`, `pyyaml`, and
  optional local Hugging Face/PyTorch extras). The supported Python surface is the `yaga` /
  `python -m yaga` launcher and `yaga.find_yaga_bin()`.

### Fixed

- Handle macOS XNU `killpg` `EPERM` on zombie-only process groups and canonicalize `/var`
  symlinked temporary paths so bounded Git and actionlint subprocesses clean up reliably on macOS.

- Preserve `YAGA_WHEEL_PLATFORM` overrides during Cargo wheel builds, resolve Windows 8.3 short
  paths in wheel verification, and preserve LF endings on Git signature fixtures across Windows
  checkouts.

- Fix UTF-8 separator rendering (`·`) in `action.yml` step-summary fallbacks and keep embedded
  Action version literals checked against release metadata.

## [0.5.0] - 2026-11-03

### Added

- Add `pull-request review check` for offline review-state snapshots (`--file`) and live GitHub
  pull requests (`--pr`, or a positive number with `--repo`) fetched through the installed
  authenticated `gh` CLI, including bounded active-review polling (`wait-seconds` /
  `--wait-seconds` `0..600`) and opt-in commit-bound PR review submission (`--submit-review
  none|approve|request-changes|both`, skipping draft pull requests). Reports support text,
  schema-v1 JSON, and GitHub annotations (including a `::notice` summary when a review is
  submitted) with exit codes `0`, `1`, and `2`, and YAGA now dogfoods automated verdict
  publication via trusted default-branch `pr-review.yml` / `pr-review-wake.yml` workflows.
- Add built-in `codex`, `copilot`, and `claude` bot presets plus custom bot identity, reaction,
  head-commit `check-runs`, `delay-seconds` (`0..300`), and `wait-seconds` (`0..600`) settings to
  `[agent-review]`. Allow omitting `[agent-review.agents]` when `required` only names built-in
  presets, default `preset`, `outcome`, and `publication` on custom agent tables, and remove the
  unused `instruction` field.

- Add `yaga policy init` (with an interactive terminal checkbox selector, explicit policy names,
  `--all`, `--skip-existing`, and `--dry-run`) and `yaga policy check` (plus `check: policy` in
  `action.yml`), backed by versioned `pydantic` and `pydantic-versions` schema families across all
  11 YAGA policy types (`commit`, `repo`, `branch`, `change`, `description`, `mode`, `path`,
  `size`, `tree`, `agent-review`, and `test`), optional `required-version` floors across current
  policy schemas, deprecated-schema reporting (`--strict`), and actionable upgrade hints on newer
  schema versions.

### Changed

- Unify YAGA's GitHub Actions into the single Marketplace-ready root `action.yml` (**YAGA Checks**,
  `uses: dariuszpanas/yaga@...`) with `check` defaulting to `commit` and supporting `policy`,
  `pr-review`, `pr-description`, `repo`, `branch`, `change`, `workflow`, `workflow-security`,
  `workflow-lint`, `mode`, `path`, `size`, `tree`, and `gate`, a startup ASCII banner
  (`NO_COLOR`-aware), structured Markdown tables in `$GITHUB_STEP_SUMMARY`, and a copy-ready
  `examples/pr-review.yml` workflow. Retire `actions/commit-check/action.yml`, keep `check: gate`
  on its isolated `python -P -S` standard-library runtime, and run `commit` and CLI checks inside
  a shared hash-locked `--no-dev` `uv` runtime outside the checkout.
- Parallelize test suite execution with `pytest-xdist` (`-n auto --dist worksteal`) in local and
  hosted CI runs.

### Fixed

- Fix `yaga --install-completion` and `yaga --show-completion` across PowerShell (`powershell` and
  `pwsh`) and POSIX shells so existing UTF-16 LE/BE and UTF-8 BOM profile encodings are preserved
  without mojibake, `Set-ExecutionPolicy Unrestricted` is never run, and native tab completion
  cleans up completion environment variables safely.
- Require lowest-supported base dependency smoke and security audits on Linux and Windows in CI.
  Release publication now waits for both platforms to audit the exact retained release wheel;
  advisories, incomplete results, and audit failures block publication.
- Switch Python Dependabot updates from pip to uv with increase-if-necessary versioning,
  validate exact hatchling and pip-audit pins against uv.lock instead of hardcoded test
  literals, and update hatchling to 1.33.0.

## [0.4.1] - 2026-10-29

### Fixed

- Require `Pygments>=2.20.0,<3` in base package metadata so minimum-supported installs
  exclude the versions affected by CVE-2022-40896 and CVE-2026-4539. This constrains the
  existing Typer/Rich dependency; YAGA does not call the affected language lexers.
- Check the dependency contract in both wheel and source-distribution metadata, and document
  advisory auditing of the actual lowest-resolved dependencies before publication separately
  from their functional CLI qualification.

## [0.4.0] - 2026-10-29

### Added

- Add installed `pull-request description check` and `github pull-request description check`
  commands for explicit Markdown files, stdin, and GitHub event bodies. Version-one policies
  check meaningful content, word and character limits, unfinished placeholders, optional task
  completion, and isolated Typos spelling. Explicit templates require ordered, filled sections
  and replacement of unchanged prompts. Reports support text, JSON, and GitHub annotations;
  existing commit checks and composite Actions retain their separate contracts.

- Check description heading structure even without a template. Default to H2 or deeper and at
  most 120 heading-text characters; reject empty headings and raw HTML heading tags. Recognize
  top-level Setext headings so a whole paragraph formatted as an H1 or H2 cannot count as prose.
  Reject templates whose headings conflict with the selected policy.

- Detect suspicious invisible characters, prose tabs, literal escaped line breaks, and unmatched
  backticks outside code and comments. Reject bare carriage returns and identify unsupported
  control characters without rendering them. Document literal UTF-8 file authoring to preserve
  Markdown through shell commands.

- Add `pull-request description check --pr` for the current body of an existing GitHub pull
  request. Accept an explicit URL or a number with `--repo`, fetch through the installed
  authenticated `gh` CLI with bounded process execution, and run the same policy/template checks
  without a checkout or Actions. File, stdin, and event checks remain offline.

- Add a separate minimum-runtime qualification helper that builds a fresh base wheel, installs
  the lowest resolved runtime dependencies outside the checkout, checks installed imports, and
  runs the shared CLI smoke checks. Its JSON receipt records actual versions and the wheel hash;
  the frozen-lock matrix and strict package build gate remain required.

- Make source types, prerequisites, network behavior, reports, repository-plan membership, and
  Action availability discoverable from installed help and the command guide, with tested local
  and complete-PR recipes.

- Document the staged-check design assessment, including index semantics, report compatibility,
  and implementation acceptance criteria. Staged execution is not included in this release.

### Fixed

- Reject Git object-path selectors in changed-path range endpoints before repository access, so
  a crafted gitlink cannot redirect the selected comparison and hide policy findings.

- Isolate installed-wheel smoke Git setup from ambient repository variables, user/system
  configuration, and templates, preserving unrelated repositories during qualification.

- Allow an explicit `CHANGE_RANGE` override for local `make ci` qualification. Document the
  independent full commit range check and the default last-commit-only comparison.

- Require `certifi>=2026.10.19` in the published `quality` extra, including wheel metadata, to
  prevent supported model-download stacks retaining older affected certificate bundles. This
  applies when installing/upgrading with the extra; base and Bedrock requirements are unchanged.

- Reject inconsistent Typos success/finding responses instead of silently accepting unexpected
  output as a clean spelling result.

- Correct the documented repository-plan key, stdout/stderr capture, lifecycle exit codes,
  quality-provider help, and the fixed GitHub Action's rejecting policy-file input.

## [0.3.0] - 2026-10-18

### Added

- Add the internal version-one test qualification policy and pure selection planner, with
  strict bounded validation, additive path/tag rules, full-suite fallback, complete variants,
  prerequisite ordering, and tested polyglot and django-ray examples.

- Add installed `test policy check` and `test plan` commands, with explicit policy/profile and
  Git range or full-profile revision inputs. Plans bind exact commit/tree and policy identities,
  carry deterministic version-one JSON digests, and explain selected suites and variants.
  Git collection remains bounded and never fetches. Planning does not run tests or enable skips;
  normalized receipt evaluation is available separately.

- Add a pure version-one executor registry and handoff API with complete fixed job mappings,
  binding/source/policy identity checks, exact variant preservation, capability preflight,
  and bounded dispatch/cell output. Add runnable polyglot and django-ray examples, installed-wheel
  smoke, and a django-ray shadow-pilot guide. Existing required CI stays enabled. Historical
  selection replay and one full shadow observation are recorded; measured selective feedback
  savings, an adoption threshold, and selective activation remain pending.

- Add pure version-one selection diagnostics and strict offline plan decoding, preserving
  source/policy identities, fallback causes, selection breadth, unclassified paths, and explicit
  baseline comparisons. Add optional separate replay diagnostics without changing existing plan
  or comparison formats. Complete reports stay within 4 MiB and make no execution claims.

- Add version-one normalized test results and pure evaluation, plus installed `test evaluate`
  with explicit plan/results files and independent policy, manifest, source, run, and attempt
  identities. Missing prerequisites or variants and non-passed outcomes block success; malformed,
  stale, duplicate, or extra results fail validation. Preserve bounded reports, offline operation,
  both Action import boundaries, and existing required CI. Selective activation remains pending.

- Add the schema-v1 boolean `dependabot-require-github-signature`, defaulting to `true`.
  Each otherwise eligible Dependabot-skipped commit must verify offline against the pinned
  GitHub signing key. Missing or failed verification runs normal checks. An explicit `false`
  retains the per-commit metadata filter; explicit PR-author exemptions remain independent.

### Fixed

- Map eight exact application-test files to application qualification in the django-ray example,
  include latency for changes to the shared Docker scenario helper, and preserve the shared lease
  dependencies added by the coordinated django-ray release work. Add complete historical
  path, unknown-path, lockfile, rename/deletion, and variant regressions. Required CI and the
  conservative full/unknown fallback behavior remain enabled.

- Narrow the opt-in Dependabot commit-message exemption per commit, so ordinary human additions
  and human rebases are checked even inside a Dependabot PR. Mixed PR titles and proposed
  messages are checked too. Signature verification requires an available trusted `gpgv` and
  adds no API or token access. The shared GitHub key does not prove exclusive bot authorship,
  and this quality exemption does not authorize skipping other checks.

## [0.2.1] - 2026-10-10

### Added

- Declare Python 3.15 support and add blocking Linux and Windows test jobs. Run the
  Python compatibility matrix against a non-editable package installation.

### Fixed

- Update locked urllib3 to 2.8.0 for upstream proxy TLS and streaming denial-of-service fixes
  in the optional Bedrock dependency chain.
- Update locked virtualenv to 21.7.13 for upstream activation-script, configuration, and
  seed-wheel verification security fixes in development tooling.
- Align the Hatchling 1.32.4 build and development pins with the lockfile and tooling contract.
- Raise the optional quality extra's PyTorch minimum to 2.13 to exclude older releases with
  known security advisories; the locked PyTorch version remains 2.14.0.
- Repair the pipx installation link in the getting-started guide.

### Changed

- Refresh CI tooling with setup-uv 10.2.0 and uv 0.13.0, including stable Python 3.15 downloads.

## [0.2.0] - 2026-09-20

### Added

- Support explicit plain-message policy and a frozen `plain-v1` starter; print incomplete,
  policy-guided drafts with `commit template` without changing files or Git.

- Introduce opt-in `warning-rules` for gradual policy adoption, with consistent schema-v1 commit
  reports containing severity and warning counts, and nonblocking annotations.

- Require bounded work-item references and constrain exact footer values through opt-in
  `required-issue-prefixes` and `footer-values` settings.

- Add frozen editable workflow starters and `config show --type` explanations of effective
  body/scope overrides, preserving the existing default starter.

- Validate proposed PR title-plus-description messages with opt-in `pull-request-message`,
  reusing full commit policy and reporting the proposed message separately.

- Allow per-type body requirements with `body-policy-by-type` and cap total prose with
  `body-max-length`, preserving existing defaults and independent title checks.

## [0.1.2] - 2026-09-20

### Fixed

- Create the GitHub Release automatically after successful PyPI publication, using the same
  validated distributions and the selected changelog notes.

- Honor optional Typos spelling checks for GitHub PR titles and commit messages, including the
  read-only Action; isolate trusted-mode spelling from ambient configuration and preserve tool errors.

### Added

- Check standalone titles with `commit check --title`, clean editor comments explicitly with
  `commit check --edit`, and choose isolated local spelling with `typos-config = "isolated"`.

- Add explicit PR-author exemptions for dependency update services and other named accounts,
  without changing the existing Dependabot option or bypassing event/head validation.

- Add opt-in initial-uppercase, final-period, URL wrapping, footer line-length, and exact colon
  trailer constraints for commit-policy consumers.
- Add a read-only trusted-default-branch commit-check Action mode with committed policy loading,
  exact fetched-head verification, and a same-repository Dependabot branch skip boundary.

## [0.1.1] - 2026-09-19

### Fixed

- Give MSYS2, Git Bash, and Cygwin users explicit shell PATH setup instructions after installation.
- Include copyable PowerShell and Bash/zsh log commands after scheduling a Windows self update.

## [0.1.0] - 2026-09-19

First public beta release.

### Added

- Add offline `required-version` checks and whole-file project precedence over global defaults.
  Project environments and automation ignore global configuration.
- Add shell and PowerShell convenience installers backed by uv, and explicit `yaga self update`
  with installation ownership checks and a dry run.
- Add a tag-triggered PyPI trusted-publishing workflow and a manual build-only release rehearsal.
  Publish the exact validated distributions with upload permissions isolated from source execution.
- Make PyPI installation the default onboarding path with uv, pipx, and pip instructions, PATH
  setup, updates, and uninstalling; keep source installs separate for development and unreleased code.
- Add the original YAGA logo to the README and documentation, and preserve the branding concept
  board alongside it.
- Add a light, dark, and system documentation theme with grouped navigation and a guided landing
  page for adopting repository checks.
- Include an ordered report-level SHA-256 fingerprint in quality JSON, text, and GitHub notices so
  online and offline runs can prove that they covered the same selected message set.
- Include a per-message SHA-256 fingerprint of the exact bounded quality-model input in text, JSON,
  and GitHub reports, making title/body coverage auditable without exposing commit text.
- Always run the quality workflow's offline cache proof even when online advisory findings occur,
  while preserving operational-error precedence.
- Use the quality workflow's task and model variables for both online and offline inference, keeping
  cache identity aligned with the actual provider selection.
- Include quality task and model identity in the Hugging Face cache key and show cache-hit state in
  the online workflow summary.
- Mark `config init --dry-run` explicitly in text and JSON reports for automation consumers.
- Add `config init --dry-run` to validate and report the generated policy without creating a file.
- Add regression coverage proving event-aware Dependabot skips remain valid for multiline commits.
- Clarify that `config init` requires lowercase commit types while keeping scopes optional and
  lowercased when present.
- Include aggregate character and token coverage counts in the GitHub quality notice, including
  complete, truncated, and unmeasured messages when per-message warnings are absent.
- Link the Agent review gate guide directly from the command reference table.
- Add a provider-neutral Agent review adapter checklist covering plan digests, multi-lens execution,
  evidence correlation, receipts, bounded summaries, and exit-code handling.
- Document Docker and actionlint troubleshooting, including bounded cleanup errors and safe
  inspection of the exact named workspace without broad Docker pruning.
- Count only parsed prose-body lines in quality coverage output, excluding recognized footer blocks.
- Include per-message body-line and model-input coverage in flagged GitHub quality annotations so
  complete-message versus title-only and truncation behavior is visible in CI output.
- Allow `commit quality` classification thresholds from `0` through `1` inclusively, including
  `0` for intentionally flagging every nonnegative classifier score.
- Added diagnostic line and column locations to standalone and pull-request text reports so local
  failures provide the same actionable position detail as JSON and GitHub output.
- Added a dedicated commit-quality guide covering input sources and modes, provider/task choices,
  configuration, model pinning, cache replay, and report interpretation.
- Added per-message quality input character counts and character-bound truncation metadata so
  provider coverage is auditable alongside token coverage.
- Made YAGA's own online and offline quality workflow explicitly select complete-message input.
- Bound the text submitted to every commit-quality provider mode to the documented 12,000
  characters, including classification input and title-only mode.
- Added configurable commit-quality `input-mode` selection between the complete message and title
  only, with the selected mode included in reports.
- Added `agent-review policy template` to emit a complete, plan-digest-bound pending receipt
  scaffold for multi-lens external adapters.
- Added escaped commit-quality output to the GitHub Actions step summary for both online and offline
  workflow passes without masking command failures.
- Added a bounded GitHub notice summarizing quality counts and provider metadata alongside warning
  annotations.
- Updated the repository commit-quality workflow to use GitHub annotations for online and offline
  model-cache checks.
- Added GitHub warning annotations for flagged `commit quality` advisory results through
  `--format github`, while provider failures remain error annotations with exit `2`.
- Refined the paragraph-splitting heuristic so punctuation-free one-line notes remain valid while
  likely sentence continuations still report `body.paragraph-format`.
- Added GitHub Actions guidance for installing the pinned Typos CLI when a repository enables
  commit-message spelling checks.
- Run the optional Typos commit-message adapter from the selected repository so `--repo` checks
  honor that checkout's `_typos.toml` configuration.
- Clarified the root README and command index so `commit quality` is described as a provider-neutral
  advisory with Hugging Face and Bedrock modes, and linked the detailed source, configuration, and
  reporting guidance.
- Added quality-provider troubleshooting guidance for CPU-only dependencies, Hugging Face cache
  reuse and offline replay, Bedrock credentials, and model coverage fields.
- Added a source-mode matrix and copyable examples for direct, file, stdin, single-commit, range,
  and default-`HEAD` `commit quality` invocations.
- Added per-message quality coverage metadata so Hugging Face text and JSON reports identify
  the measured input-token count and whether the configured input-token window truncated the model
  input.
- Added configurable Hugging Face quality input windows through `max-input-tokens` and
  `--max-input-tokens`, with the effective bound included in text and JSON reports.
- Added concrete passing and failing examples for the explicit paragraph-splitting check, including
  its continuation-aware punctuation heuristic and valid one-line notes.

- Added JSON output for `agent-review policy check`, including the validated lens counts, required
  lens order, aggregation mode, and matching plan digest.
- Added deterministic Agent review plan digests so adapter result receipts cannot be evaluated
  against a different lens configuration.
- Added the opt-in `yaga commit quality` advisory using a pinned local Hugging Face model, with
  offline cache support and versioned text/JSON reports.
- Extended commit quality with configurable Hugging Face classification/seq2seq tasks and an
  optional Amazon Bedrock Converse adapter using Nova Micro by default.
- Added strict `[commit.quality]` configuration defaults with per-invocation CLI overrides; secrets
  remain outside YAGA policy files.
- Added configurable paragraph-splitting enforcement that detects likely sentence breaks across
  blank lines, leaving standalone short paragraphs and list items valid.

### Changed

- Focus the README on problems YAGA solves and routes into documentation. Move detailed contracts
  to provider references and add a guide for evaluating and adopting YAGA in another repository's CI.
- Run the full test suite on Windows with Python 3.12 as well as Linux with Python 3.12–3.14,
  including the Windows Git executable and process-containment regressions.
- Cache the verified Cargo registry used to install the pinned Typos CLI, reducing repeated network
  downloads without caching an executable supplied by pull-request code.
- Clarify the command synopsis so `commit quality` is identified as a provider-backed advisory,
  including the Hugging Face and Bedrock modes documented below.
- Enable the bounded Typos commit-message check in YAGA's own policy and install the pinned CLI in
  the hosted commit-policy and CI workflows.
- Resolve Linux quality dependencies from PyTorch's CPU wheel index so CPU-only model checks do not
  download the CUDA runtime stack.
- Added `--format github` to standalone `commit check`, producing bounded escaped annotations,
  pass/fail totals, and compact rule-count summaries for ordinary CI ranges.
- Isolated the GitHub/Codex connector under the Agent review provider namespace and routed the
  composite Action through a provider-neutral Agent review runtime entrypoint.
- Documented the distinction between complete selected-message line counts and the 512-token
  Hugging Face model input window, so quality reports are not mistaken for full semantic coverage.
- Clarified `body.paragraph-format` diagnostics so failures identify the likely sentence split
  across blank lines instead of reporting an arbitrary paragraph count.

- Expanded Agent review documentation with the digest-bound adapter handoff, receipt lifecycle,
  generic preset-label semantics, and GitHub-format publishing example.
- Replaced the confusing numeric consecutive-single-line paragraph setting with explicit
  `body-paragraph-splitting = "skip" | "check"` configuration.
- Agent review plan digests are now visible in text plans and evaluation summaries as well as JSON.
- Quality reports now state how many body lines were included in each model invocation, making
  title-only and multiline checks distinguishable without printing the full commit message.
- Documented the classification, seq2seq, and Bedrock quality modes, including Hugging Face cache
  reuse, offline replay, credential boundaries, and configuration precedence.
- Aligned the repository and hosted workflows on uv `0.12.7`, the runtime supported by Dependabot.
- Kept the public review lifecycle provider-neutral as the Agent review gate while retaining
  provider-specific adapters behind configurable presets and named lenses.

### Fixed

- Serve the README logo from public documentation and use absolute package-description links.
  Validate the rendered wheel description during the package build.
- Restore the documentation error page's skip-to-content target.
- Accept uv 0.12.7 and newer for local development while keeping CI's exact tool pin.
  Document the external tools required by the full development gate.
- Select only pull-request commits in the quality workflow, use an exact commit for manual runs,
  and treat unexpected process exits as operational failures.
- Resolve quality defaults for the selected provider, so Bedrock does not inherit a Hugging Face
  model or revision, and render empty-message assessments without crashing.
- Normalize deeply nested and invalid-Unicode Agent review receipts to formatted operational
  errors with exit `2`.
- Keep one release-history source, correct model revision examples, and make checkout quick-start
  messages pass the repository's required-body policy.
- Include a bounded sanitized Docker cause when actionlint container or workspace cleanup fails,
  making daemon and resource-state errors actionable in local and CI reports.
- Count body lines correctly in commit-quality reports when messages use Windows CRLF line
  endings.
- Reject invalid Bedrock `seq2seq` quality configuration while loading policy files instead of
  waiting until the advisory command runs.
- Keep Bedrock quality reports free of Hugging Face model revisions, which the Bedrock adapter does
  not consume.
- Refined paragraph enforcement to catch likely blank-line sentence splitting without treating every
  one-line prose paragraph as a failure; the check uses punctuation and paragraph-shape clues.
- Added a bounded findings-by-rule summary to GitHub commit-policy output so failed rule codes are
  visible in workflow logs and step summaries.

### Security

- Reject Windows command scripts as Git executables and reject path selectors in commit and range
  inputs before launching Git.
- Enforce Typos output limits during execution and contain its process tree, including input
  backpressure and descendant-held pipes, within the timeout and bounded cleanup window.
- Reject configured lens policies in the retained GitHub review adapter because it cannot execute
  their instructions or bind its completion evidence to their plan digest. Provider-neutral
  plan/template/evaluate commands remain available to external adapters.
- Require full 40-character Hugging Face commit revisions rather than accepting short hexadecimal
  names that can resolve as mutable references.
- Updated the optional Hugging Face `transformers` extra to the patched 5.x line and refreshed the
  lockfile, closing the active model-initialization and model-save security advisories.

This page is the single release-history source, linked from the root `CHANGELOG.md`.
It follows [Keep a Changelog 1.1.0](https://keepachangelog.com/en/1.1.0/)
and uses [Semantic Versioning](https://semver.org/spec/v2.0.0.html) for releases.

## How entries are organized

Keep an `## [Unreleased]` section at the top while work is in progress. Group notable changes under
the standard headings:

| Heading | Use it for |
| --- | --- |
| `Added` | New features or supported interfaces. |
| `Changed` | Changes to existing behavior or configuration. |
| `Deprecated` | Supported behavior scheduled for removal. |
| `Removed` | Behavior or interfaces no longer present. |
| `Fixed` | Bug fixes and corrected regressions. |
| `Security` | Vulnerability fixes or security-boundary changes. |

Write entries for users and integrators, not one line per commit. Explain the observable behavior,
the affected command or configuration surface, and any migration or security consequence. Keep
entries concise, linkable, and in reverse chronological release order. Use ISO 8601 dates
(`YYYY-MM-DD`) when a version is released.

## YAGA release workflow

See [Releasing YAGA](releasing.md) for trusted-publisher setup, rehearsals, and publication checks.

Before a release:

1. Review the `Unreleased` entries against the merged changes and remove implementation noise.
2. Move the entries into a version heading such as `## [0.1.0] - 2026-09-10`.
3. Add a fresh empty `Unreleased` section above the release.
4. Add comparison links at the bottom once the tag exists.
5. Run `uv run make ci`, verify the exact built artifact, and publish only when explicitly authorized.

The changelog complements commits and GitHub Releases: commits explain implementation steps,
whereas this file summarizes the notable result for people adopting a version.
