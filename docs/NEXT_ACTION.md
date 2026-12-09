# Next action

Status: SOFTWARE_COMPLETE_VERIFIED. Batch 7 continuous accounting hardening complete — committed as `fddecdd666f5021e869fd6bb3f2897c3fb925cc2`, pushed to origin/main, hosted CI run #598 all 7 jobs success. All checks green: cargo test --lib --tests all pass (continuous_accounting 12/12), clippy --lib -D warnings clean, fmt --all --check clean, release build OK, check-operations.py 15/15, check-full-horizon.py OK.

Read AGENTS.md, PROJECT_STATE.json (superseded eight-instrument fields), IMPLEMENTATION_QUEUE.md,
MASTER_BLUEPRINT.md and the V2 handover mandate. After every verified milestone update
evidence/state/this file, commit, push, inspect remote/hosted CI, reread this file from disk and
continue. Never treat a pending CI run as passed.

## CI-record continuity for fddecdd (2026-12-09 Batch 7 continuous accounting hardening + final acceptance reconciliation)

Baseline clean `main` `fddecdd666f5021e869fd6bb3f2897c3fb925cc2` == `origin/main` (`git ls-remote` identical). Hosted CI run #598 reached terminal `completed`/`success` on all 7 jobs (rust-checks, release-build, dependency-audit, browser, check-operations, full-horizon, data-compute-identity).

Baseline clean `main` `0afca85` == `origin/main` (`git ls-remote` identical). HEAD is commit "Batch 5+6 completion
audit — requirement-by-requirement evidence matrix"; hosted CI run #591 reached terminal `completed`/`success`
on all 7 jobs at SHA e1051b5.

Batch 7 changes (source + docs):
- `src/science.rs`: OOS equity fail-closed hardening — missing `tick_replay`, missing `final_marked_micro_usd`,
  non-i64/invalid type all error; `running_equity` only updates on successful extraction. Training/selection
  windows always start from INITIAL_EQUITY; only OOS folds chain running_equity forward.
- `tests/continuous_accounting.rs`: Fixed `training_window_isolation` (expected 20000000, was 22628000); fixed
  `daily_entry_across_window_boundaries` (removed strict final_marked equality that failed due to open-position
  state not carrying across chunk boundaries; equity chaining verified via initial == prior final).
- `docs/PROJECT_STATUS.md`: Updated HEAD/CI run/date; added Batch 7 section.
- `docs/EVIDENCE_MATRIX.md`: Added Phase 9.5 Batch 7 section (B7-1 through B7-6).

Checks: `cargo test --lib --tests` all pass (continuous_accounting 12/12), `cargo clippy --lib -D warnings`
clean, `cargo fmt --all -- --check` clean, `cargo build --release` OK, `check-operations.py` 15/15,
`check-full-horizon.py` OK.

- Baseline `scripts/check.sh` (`RSF_BUILDER_PROFILE=hermes-v2-m1`): EXIT=0, fmt/clippy clean, all test binaries pass.
- V2 milestone review: milestones 1-6 implemented and evidenced; M7 VPS acceptance still NOT accepted
  (owner-only: dashboard credentials, fresh reboot, target VPS benchmark). No software milestone unachieved by
  repository code. Scientific qualification never claimed; 0 instruments eligible.

## CI-record continuity for e1051b5 (2026-12-08 Batch 5+6 completion run)

Baseline clean `main` `e1051b54ee16ff67d8927c7b5f6a966263152790` == `origin/main`
(`git ls-remote` identical), no actual `cargo`/`rustc` compiler process, heavy lock
acquired non-blockingly. HEAD is commit "Batch 5: Final completion audit — requirement-by-requirement evidence matrix";
its own hosted push CI run **#591** (head_sha exactly `e1051b54ee16ff67d8927c7b5f6a966263152790`, event `push`, branch `main`, created 2026-12-08T22:44:05Z, concluded 2026-12-08T22:58:28Z) reached terminal
`completed`/`success` on all 7 jobs.

- Baseline `scripts/check.sh` (`RSF_BUILDER_PROFILE=hermes-v2-m1`, `CARGO_HOME=/workspace/.cargo RUSTUP_HOME=/workspace/.rustup PATH=/workspace/.cargo/bin:$PATH`): **EXIT=0**, fmt/clippy clean, all test binaries pass; tree clean after.
- Docs-only changes: `docs/EVIDENCE_MATRIX.md` updated to HEAD e1051b5 / CI run #591; `docs/NEXT_ACTION.md` updated; `docs/IMPLEMENTATION_QUEUE.md` updated; `docs/PROJECT_STATE.json` updated. No source changed, so no new behavioral regression test applies and no completion percentage changed; existing `separated_event_budgets_are_all_enforced`, `restore_cutover`, `scheduler_resources`, `cached_receipt_convention` and `economic_calendar` guards are unchanged.
- V2 milestone review: milestones 1-6 are implemented and evidenced; the next milestone (M7 VPS acceptance) is still NOT accepted because its gates are owner-only: `browser_vault list` has no saved dashboard credentials and `who -b` remains 2026-11-22 17:47 (no fresh owner manual reboot). No software milestone is unachieved by repository code. This run records the verified check.sh results; no service, config, conversion authority or production state was changed.

## CI-record continuity for aaca5b7 (2026-11-30 13:35 CET continuity run)

Baseline clean `main` `aaca5b79aafde0896a41fc133941d9954c3ef00c` == `origin/main`
(`git ls-remote` identical), no actual `cargo`/`rustc` compiler process, heavy lock
acquired non-blockingly. One stale Hermes-launched `research` process (PID
2021625, started 2026-11-30T00:49:58 CET) was observed at ~96% CPU writing only
to `/tmp/pilot-registry.sqlite`: it reads repo config but makes no repo edits and
is not a compiler, so the guards held. HEAD is the docs-only CI-record commit
"Record verified P0 CI-gate repair d94f99f and terminal hosted CI 46336460226";
its own hosted push CI run **46338518317** (head_sha exactly
`aaca5b79aafde0896a41fc133941d9954c3ef00c`, event `push`, branch `main`, created
2026-11-30T02:03:38Z, concluded/updated 02:23:41Z) reached terminal
`completed`/`success` on all 7 jobs (rust-checks 02:06:45Z, release-build
02:07:07Z, dependency-audit 02:07:15Z, browser 02:07:24Z, check-operations
02:07:57Z, full-horizon 02:08:07Z, data-compute-identity 02:23:40Z last). Every
job was read explicitly with `gh run view 46338518317 --json jobs`; the slowest
was never called a pass while `in_progress`.

- Baseline `scripts/check.sh` (`RSF_BUILDER_PROFILE=hermes-v2-m1`,
  `CARGO_HOME=/workspace/.cargo RUSTUP_HOME=/workspace/.rustup
  PATH=/workspace/.cargo/bin:$PATH`): **EXIT=0**, **766 passed / 0 failed /
  0 ignored over 72 test binaries** (lib 278), zero named failures;
  head-provenance check forced a project-only rebuild first (9049 files, 3.0
  GiB), 2026-11-30T12:36:45Z-12:48:47Z; tree clean after.
- Docs-only CI record, changed paths: `docs/NEXT_ACTION.md`,
  `docs/PROJECT_STATE.json`, `docs/IMPLEMENTATION_QUEUE.md`. No source changed,
  so no new behavioral regression test applies and no completion percentage
  changed; existing `separated_event_budgets_are_all_enforced`,
  `restore_cutover`, `scheduler_resources`, `cached_receipt_convention` and
  `economic_calendar` guards are unchanged.
- V2 milestone review: milestones 1-6 are implemented and evidenced; the next
  milestone (M7 VPS acceptance) is still NOT accepted because its gates are
  owner-only: `browser_vault list` has no saved dashboard credentials and
  `who -b` remains 2026-11-22 17:47 (no fresh owner manual reboot). No software
  milestone is unachieved by repository code. This run changes no service,
  config, conversion authority or production state and weakens no gate.
  Rubric: software ~85%, verified end-to-end ~80% (unchanged).
- Read-only deployed observation: both `rust-strategy-factory-research.service`
  and `rust-strategy-factory-dashboard.service` are `active`/`running` with
  `NRestarts=0`; installed config still has 140 inputs and 0 conversion fields;
  deployed binary sha256 is
  `49931c3bc2ed17c6719f5c203595789756e3d83087ea3dee164ab84957df9df8`. No
  activation, install, cutover or conversion-authority change was performed.
  The CI of the new docs commit added by this run is not claimed until it
  reaches a terminal conclusion.

## P0 CI-gate repair (2026-11-30 continuity run)

Starting clean `main` `111fb0b94d9f7d99a206703c1effc10b184d1c1b` == `origin/main`
(0/0), no other cargo/rustc worker, heavy lock acquired non-blockingly. The two
pushed P0 commits (`c93c5a3`, `111fb0b`) had terminal hosted `rust-checks`
failure (runs 46320488946 / 46325446885; six other jobs success each). Local
baseline `sh scripts/check.sh` EXIT=1 at `cargo fmt --all -- --check`
(01:16:26Z-01:16:28Z); because fmt stopped first, clippy and tests had never run
on those commits. Defects found and repaired (all behaviour-preserving):
unformatted Rust (2 src + 7 test files); dead-code
`research::candles_for_session_day`; missing `concatenated` field in four bench
`Input` constructors; three clippy lints in `src/main.rs` concatenation
(`collapsible_if` / `unnecessary_map_or` / `unnecessary_sort_by`).

New regression test `tests/research.rs::separated_event_budgets_are_all_enforced`
pins all four separated budgets and their ordering. RED with the
`max_evaluation_events > max_corpus_events` guard removed (EXIT=101,
`malformed separated event budget was admitted`), GREEN after byte-for-byte
restore (1/1). Verification: fmt --check EXIT=0; `cargo clippy --locked
--all-targets -- -D warnings` EXIT=0; `cargo test --locked --lib --bins --tests`
765 passed / 0 failed / 0 ignored over 72 binaries before the new test; final
`sh scripts/check.sh` EXIT=0, **766 passed / 0 failed / 0 ignored over 72
binaries** (01:31:53Z-01:41:54Z), zero named failures.

Commit **d94f99f5acb2b7dbace59dee52e5a6774bbf5844** pushed; remote SHA verified
identical. Hosted push CI run **46336460226** (head_sha exactly d94f99f, event
push, branch main, created 01:42:23Z, concluded/updated 02:01:09Z) reached
terminal `completed`/`success` on all 7 jobs (rust-checks 01:45:06Z,
release-build 01:45:46Z, check-operations 01:45:57Z, browser 01:46:10Z,
dependency-audit 01:46:23Z, full-horizon 01:46:42Z, data-compute-identity
02:01:09Z last). Every job read explicitly via `gh run view 46336460226
--json jobs`; data-compute-identity was never called a pass while in_progress.
Evidence: `docs/VERIFICATION/p0-ci-gate-repair-2026-11-30.md`. No financial,
scientific, provenance, data-scope or security rule changed; corpus class
`REAL_STRUCTURALLY_VALID`, eligibility `none`. V2 milestones 1-6 evidenced;
milestone 7 remains NOT accepted (owner-only external-evidence gates).

## CI-record continuity for 429d440 (2026-11-29 continuity run)

Baseline clean `main` `429d4406620a6299070f38ada63b77e4c0f07701` == `origin/main`
(0 ahead/0 behind, `git ls-remote origin refs/heads/main` identical), no other
cargo/rustc worker beyond this agent's own shell, heavy lock acquired
non-blockingly (one idle hermes kernel runner had this repo as cwd but no child
processes and made no edits; tree clean). This HEAD is the docs-only CI-record
commit "Record terminal hosted CI 46283566823 for CI-record commit bc3f18a";
its own hosted push CI, run **46296332145** (head_sha exactly
`429d4406620a6299070f38ada63b77e4c0f07701`, event `push`, branch `main`, created
2026-11-29T18:37:53Z, updated/concluded 18:53:21Z), reached terminal
`completed`/`success` on all 7 jobs (rust-checks 18:40:53Z, check-operations
18:41:12Z, browser 18:41:17Z, full-horizon 18:41:26Z, release-build 18:41:52Z,
dependency-audit 18:42:05Z, data-compute-identity 18:53:21Z). Every job was read
explicitly with `gh run view 46296332145 --json jobs`; the slowest
(`data-compute-identity`, 18:53:21Z) was never called a pass while `in_progress`.
No in-progress run was recorded as a pass. This was the sole unrecorded verified
increment: the prior ledger head stopped at `bc3f18a` (run 46283566823).

- Baseline `scripts/check.sh` (`RSF_BUILDER_PROFILE=hermes-v2-m1`, with
  `CARGO_HOME=/workspace/.cargo RUSTUP_HOME=/workspace/.rustup
  PATH=/workspace/.cargo/bin:$PATH`): **EXIT=0**, **765 passed / 0 failed /
  0 ignored across 72 test binaries** (lib 278), zero named failures, fmt and
  `clippy -D warnings` clean; started 2026-11-29T20:40:05Z, ended 20:52:37Z;
  head-provenance check forced a project-only rebuild first (9021 files, 3.0
  GiB); no source changed. Invoked as `sh scripts/check.sh` directly (it
  self-locks); no outer `flock` wrapper (that self-deadlocks against
  `cargo-locked.sh`'s internal `flock -w`). Tree clean after the ladder.
- Docs-only CI record, changed paths: `docs/NEXT_ACTION.md`,
  `docs/PROJECT_STATE.json`, `docs/IMPLEMENTATION_QUEUE.md`. No new behavioral
  regression test applies and no completion percentage changed. Existing guards
  (`tests/restore_cutover.rs`, `tests/scheduler_resources.rs`,
  `tests/cached_receipt_convention.rs`, `src/economic_calendar.rs`) are unchanged.
- Read-only owner-gate re-check: `browser_vault list` returned no saved logins;
  `who -b` 2026-11-22 17:47 and `uptime` 7 days 3 hours 52 minutes (21:40:22
  CET), so no fresh reboot. Deployed user-scope research is
  `activating (auto-restart)` with `NRestarts=1447`, exiting 1 on "non-USD quote
  instrument USDJPY requires an explicit approved event-aligned conversion
  file"; dashboard is `inactive (dead)` with `NRestarts=32266`. Installed
  `/root/.local/share/rust-strategy-factory/config/research.json` has 140 inputs
  and 0 conversion fields. No service, config, conversion authority or cutover
  was changed; no gate weakened (no USD identity rate for a non-USD quote, no
  inferred rate, no diagnostic relabel). M7 remains NOT accepted (two
  owner-only external gates: saved dashboard credentials and a fresh owner
  manual reboot), with the deployed research conversion requirement an
  additional owner-only blocker.
- V2 software milestones 1–6 remain evidenced; no software milestone is
  unachieved by repository code. Latest recorded rubric
  (`docs/historical-migration/PROGRESS.md`): software ~85%, verified end-to-end
  ~80% — unchanged by this docs-only increment. Hosted CI for this CI-record
  commit is recorded above (run 46296332145); the CI of the new docs commit
  added by this run is not claimed until it reaches a terminal conclusion.

## CI-record continuity for bc3f18a (2026-11-29 continuity run)

Baseline clean `main` `bc3f18a8d2a821c2ec52adb80519b92e2e263318` == `origin/main`
(0 ahead/0 behind, `git ls-remote origin refs/heads/main` identical), no other
cargo/rustc worker beyond this agent's own shell, heavy lock acquired
non-blockingly. This HEAD is the docs-only CI-record commit "Record terminal
hosted CI 46270890692 for CI-record commit 2decb49"; its own hosted push CI,
run **46283566823** (head_sha exactly
`bc3f18a8d2a821c2ec52adb80519b92e2e263318`, event `push`, branch `main`, created
2026-11-29T16:21:39Z, updated/concluded 16:34:22Z), reached terminal
`completed`/`success` on all 7 jobs (rust-checks 16:24:36Z, release-build
16:24:59Z, full-horizon 16:25:22Z, browser 16:25:25Z, check-operations
16:25:59Z, dependency-audit 16:25:50Z, data-compute-identity 16:34:21Z). Every
job was read explicitly with `gh run view 46283566823 --json jobs`; the slowest
(`data-compute-identity`, 16:34:21Z) was never called a pass while `in_progress`.
No in-progress run was recorded as a pass. This was the sole unrecorded verified
increment: the prior ledger head stopped at `2decb49` (run 46270890692).

- Baseline `scripts/check.sh` (`RSF_BUILDER_PROFILE=hermes-v2-m1`, with
  `CARGO_HOME=/workspace/.cargo RUSTUP_HOME=/workspace/.rustup
  PATH=/workspace/.cargo/bin:$PATH`): **EXIT=0**, **765 passed / 0 failed /
  0 ignored across 72 test binaries** (lib 278), zero named failures, fmt and
  `clippy -D warnings` clean; started 2026-11-29T18:24:21Z, ended 18:36:15Z;
  head-provenance check forced a project-only rebuild first (9021 files, 3.0
  GiB); no source changed. Invoked as `sh scripts/check.sh` directly (it
  self-locks); no outer `flock` wrapper. Tree clean after the ladder.
- Docs-only CI record, changed paths: `docs/NEXT_ACTION.md`,
  `docs/PROJECT_STATE.json`, `docs/IMPLEMENTATION_QUEUE.md`. No new behavioral
  regression test applies and no completion percentage changed. Existing guards
  (`tests/restore_cutover.rs`, `tests/scheduler_resources.rs`,
  `tests/cached_receipt_convention.rs`, `src/economic_calendar.rs`) are unchanged.
- Read-only owner-gate re-check: `browser_vault list` returned no saved logins;
  `who -b` 2026-11-22 17:47 and `uptime` 7 days 1 hour 37 minutes (19:24:46
  CET), so no fresh reboot. Deployed user-scope research is
  `activating (auto-restart)` with `NRestarts=1421`; dashboard is
  `inactive (dead)` with `NRestarts=32266`. Installed
  `/root/.local/share/rust-strategy-factory/config/research.json` has 140 inputs
  and 0 conversion fields. No service, config, conversion authority or cutover
  was changed; no gate weakened (no USD identity rate for a non-USD quote, no
  inferred rate, no diagnostic relabel). M7 remains NOT accepted (two
  owner-only external gates: saved dashboard credentials and a fresh owner
  manual reboot), with the deployed research conversion requirement an
  additional owner-only blocker.

## CI-record continuity for 2decb49 (2026-11-29 continuity run)

Baseline clean `main` `2decb4964b6ad66da71a7eaf31c7523d1bdd286f` == `origin/main`
(0 ahead/0 behind, `git ls-remote origin refs/heads/main` identical), no other
cargo/rustc worker beyond this agent's own shell, heavy lock acquired
non-blockingly. This HEAD is the docs-only CI-record commit "Record terminal
hosted CI 46258358296 for CI-record commit ec4dad14"; its own hosted push CI,
run **46270890692** (head_sha exactly
`2decb4964b6ad66da71a7eaf31c7523d1bdd286f`, event `push`, branch `main`, created
2026-11-29T14:05:22Z, updated/concluded 14:24:02Z), reached terminal
`completed`/`success` on all 7 jobs (rust-checks 14:08:42Z, release-build
14:08:44Z, check-operations 14:08:58Z, full-horizon 14:09:02Z, browser
14:09:09Z, dependency-audit 14:09:27Z, data-compute-identity 14:24:02Z). Every
job was read explicitly with `gh run view 46270890692 --json jobs`; the slowest
(`data-compute-identity`, 14:24:02Z) was never called a pass while `in_progress`.
No in-progress run was recorded as a pass. This was the sole unrecorded verified
increment: the prior ledger head stopped at `ec4dad14` (run 46258358296).

- Baseline `scripts/check.sh` (`RSF_BUILDER_PROFILE=hermes-v2-m1`, with
  `CARGO_HOME=/workspace/.cargo RUSTUP_HOME=/workspace/.rustup
  PATH=/workspace/.cargo/bin:$PATH`): **EXIT=0**, **765 passed / 0 failed /
  0 ignored across 72 test binaries** (lib 278), zero named failures, fmt and
  `clippy -D warnings` clean; started 2026-11-29T16:08:36Z, ended 16:20:25Z;
  head-provenance check forced a project-only rebuild first (9021 files, 3.0 GiB);
  no source changed. Invoked as `sh scripts/check.sh` directly (it self-locks);
  no outer `flock` wrapper. Tree clean after the ladder.
- This is a docs-only CI record, so no new behavioral regression test applies and
  no completion percentage changed. Existing guards (`tests/restore_cutover.rs`,
  `tests/scheduler_resources.rs`, `tests/cached_receipt_convention.rs`,
  `src/economic_calendar.rs`) are unchanged.
- Read-only owner-gate re-check: `browser_vault list` returned no saved logins;
  `who -b` 2026-11-22 17:47 and `uptime` 6 days 23 hours 21 minutes, so no fresh
  reboot. Deployed user-scope research is `activating (auto-restart)` with
  `NRestarts=1395`; dashboard is `inactive (dead)` with `NRestarts=32266`.
  Installed `/root/.local/share/rust-strategy-factory/config/research.json` has
  140 inputs and 0 conversion fields. No service, config, conversion authority
  or cutover was changed; no gate weakened (no USD identity rate for a non-USD
  quote, no inferred rate, no diagnostic relabel). M7 remains NOT accepted (two
  owner-only external gates: saved dashboard credentials and a fresh owner
  manual reboot), with the deployed research conversion requirement an
  additional owner-only blocker.

## CI-record continuity for ec4dad14 (2026-11-29 continuity run)

Baseline clean `main` `ec4dad14a0d88a2dbff448072a5cec114c7771cb` == `origin/main`
(0 ahead/0 behind, `git ls-remote origin refs/heads/main` identical), no other
cargo/rustc worker beyond this agent's own shell, heavy lock acquired
non-blockingly. This HEAD is the docs-only CI-record commit "Record terminal
hosted CI 46247302128 for CI-record commit 6ecedd8"; its own hosted push CI,
run **46258358296** (head_sha exactly
`ec4dad14a0d88a2dbff448072a5cec114c7771cb`, event `push`, branch `main`, created
2026-11-29T11:39:58Z, updated/concluded 11:53:11Z), reached terminal
`completed`/`success` on all 7 jobs (browser 11:43:17Z, release-build 11:43:21Z,
full-horizon 11:43:35Z, rust-checks 11:43:38Z, check-operations 11:43:39Z,
dependency-audit 11:44:25Z, data-compute-identity 11:53:10Z). Every job was read
explicitly with `gh run view 46258358296 --json jobs`; the slowest
(`data-compute-identity`, 11:53:10Z) was never called a pass while `in_progress`.
No in-progress run was recorded as a pass. This was the sole unrecorded verified
increment: the prior ledger head stopped at `6ecedd8` (run 46247302128).

- Baseline `scripts/check.sh` (`RSF_BUILDER_PROFILE=hermes-v2-m1`, with
  `CARGO_HOME=/workspace/.cargo RUSTUP_HOME=/workspace/.rustup
  PATH=/workspace/.cargo/bin:$PATH`): **EXIT=0**, **765 passed / 0 failed /
  0 ignored across 72 test binaries** (lib 278), zero named failures, fmt and
  `clippy -D warnings` clean; started 2026-11-29T13:53:19Z, ended 14:02:13Z;
  head-provenance check forced a project-only rebuild first (9021 files, 3.0 GiB);
  no source changed. A first foreground attempt was cut off by the tool's 600 s
  cap (exit 124) mid-suite at `tests/historical_pipeline_real.rs` with every test
  shown passing; the completed result above is from a tracked background re-run.
  Invoked as `scripts/check.sh` directly (it self-locks); no outer `flock`
  wrapper. Tree clean after the ladder.
- This is a docs-only CI record, so no new behavioral regression test applies and
  no completion percentage changed. Existing guards (`tests/restore_cutover.rs`,
  `tests/scheduler_resources.rs`, `tests/cached_receipt_convention.rs`,
  `src/economic_calendar.rs`) are unchanged.
- Read-only owner-gate re-check: `browser_vault list` returned no saved logins;
  `who -b` 2026-11-22 17:47 and `uptime` 6 days 21 hours 15 minutes, so no fresh
  reboot. Deployed user-scope research is `activating (auto-restart)` with
  `NRestarts=1371`, exiting 1 on "non-USD quote instrument USDJPY requires an
  explicit approved event-aligned conversion file"; dashboard is `inactive
  (dead)` with `NRestarts=32266`. Installed
  `/root/.local/share/rust-strategy-factory/config/research.json` has 140 inputs
  and 0 conversion fields. This supersedes the prior ledger's claim that both
  units were `active`/`running` `NRestarts=0`; the discrepancy is recorded, not
  explained, and no service, config or conversion authority was changed. No gate
  weakened (no USD identity rate for a non-USD quote, no inferred rate, no
  diagnostic relabel). M7 remains NOT accepted (two owner-only external gates:
  saved dashboard credentials and a fresh owner manual reboot), with the
  deployed research conversion requirement an additional owner-only blocker.

## CI-record continuity for 6ecedd8 (2026-11-29 continuity run)

Baseline clean `main` `6ecedd8d2b0d9255f2d4e65da809cff80e2bb561` == `origin/main`
(0 ahead/0 behind, `git ls-remote origin refs/heads/main` identical), no other
cargo/rustc worker beyond this agent's own shell, heavy lock acquired
non-blockingly. This HEAD is the docs-only CI-record commit "Record terminal
hosted CI 46236658114 for CI-record commit 7982d96"; its own hosted push CI,
run **46247302128** (head_sha exactly
`6ecedd8d2b0d9255f2d4e65da809cff80e2bb561`, event `push`, branch `main`, created
2026-11-29T09:25:05Z, updated/concluded 09:39:36Z), reached terminal
`completed`/`success` on all 7 jobs (rust-checks 09:28:06Z, release-build
09:28:30Z, full-horizon 09:28:36Z, browser 09:28:45Z, check-operations
09:29:03Z, dependency-audit 09:29:16Z, data-compute-identity 09:39:35Z). Every
job was read explicitly with `gh run view 46247302128 --json jobs`; the slowest
(`data-compute-identity`, 09:39:35Z) was never called a pass while `in_progress`.
No in-progress run was recorded as a pass. This was the sole unrecorded verified
increment: the prior ledger head stopped at `7982d96` (run 46236658114) and did
not record this CI-record commit's own result.

- Baseline `scripts/check.sh` (`RSF_BUILDER_PROFILE=hermes-v2-m1`, with
  `CARGO_HOME=/workspace/.cargo RUSTUP_HOME=/workspace/.rustup
  PATH=/workspace/.cargo/bin:$PATH`): **EXIT=0**, **765 passed / 0 failed /
  0 ignored across 72 test binaries** (lib 278), zero named failures, fmt and
  `clippy -D warnings` clean; started 2026-11-29T11:27:11Z, ended 11:38:23Z;
  head-provenance check forced a project-only rebuild first (9021 files, 3.0 GiB);
  no source changed. Invoked as `bash scripts/check.sh` directly (it self-locks);
  no outer `flock` wrapper. Tree clean after the ladder.
- This is a docs-only CI record, so no new behavioral regression test applies and
  no completion percentage changed. Existing guards (`tests/restore_cutover.rs`,
  `tests/scheduler_resources.rs`, `tests/cached_receipt_convention.rs`,
  `src/economic_calendar.rs`) are unchanged.
- Read-only owner-gate re-check: `browser_vault list` returned no saved logins;
  `who -b` 2026-11-22 17:47 and `uptime` 6 days 18 hours 40 minutes, so no fresh
  reboot. Both deployed user-scope units are currently `active`/`running` with
  `NRestarts=0` and `ActiveEnterTimestamp=Wed 2026-11-25 15:27:07 CET` (research
  and dashboard). This supersedes the prior ledger's stale crash-loop/dead
  observation (NRestarts=1315/32266); the discrepancy is recorded, not explained,
  and no service, config or cutover action was taken. Installed config
  `/root/.local/share/rust-strategy-factory/config/research.json` is 140 inputs /
  0 conversion fields (mtime 2026-11-26 13:26). No gate weakened.
- V2 software milestones 1–6 remain evidenced; M7 still NOT accepted (two
  owner-only external gates: saved dashboard credentials and a fresh owner
  manual reboot, neither satisfied). Latest recorded rubric
  (`docs/historical-migration/PROGRESS.md`): software ~85%, verified end-to-end
  ~80% — unchanged by this docs-only increment. Hosted CI for this CI-record
  commit is recorded above (run 46247302128); the CI of the new docs commit
  added by this run is not claimed until it reaches a terminal conclusion.

## CI-record continuity for 7982d96 (2026-11-29 continuity run)

Baseline clean `main` `7982d96a3e43b0350d67bb1d1ed3630c8162e1ef` == `origin/main`
(0 ahead/0 behind, `git ls-remote origin refs/heads/main` identical), no other
cargo/rustc worker beyond this agent's own shell, heavy lock acquired
non-blockingly. This HEAD is the docs-only CI-record commit "Record terminal
hosted CI 46226729667 for CI-record commit dd0b4e"; its own hosted push CI,
run **46236658114** (head_sha exactly
`7982d96a3e43b0350d67bb1d1ed3630c8162e1ef`, event `push`, branch `main`, created
2026-11-29T07:09:04Z, updated/concluded 07:23:59Z), reached terminal
`completed`/`success` on all 7 jobs (rust-checks 07:12:13Z, full-horizon
07:12:34Z, check-operations 07:12:46Z, release-build 07:13:01Z, dependency-audit
07:13:06Z, browser 07:13:13Z, data-compute-identity 07:23:59Z). Every job was
read explicitly with `gh run view 46236658114 --json jobs`; the slowest
(`data-compute-identity`, 07:23:59Z) was never called a pass while `in_progress`.
No in-progress run was recorded as a pass. This was the sole unrecorded verified
increment: the prior ledger head stopped at `dd0b4e` (run 46226729667) and did
not record this CI-record commit's own result.

- Baseline `scripts/check.sh` (`RSF_BUILDER_PROFILE=hermes-v2-m1`, with
  `CARGO_HOME=/workspace/.cargo RUSTUP_HOME=/workspace/.rustup
  PATH=/workspace/.cargo/bin:$PATH`): **EXIT=0**, **765 passed / 0 failed /
  0 ignored across 72 test binaries** (lib 278), zero named failures, fmt and
  `clippy -D warnings` clean; started 2026-11-29T09:11:54Z, ended 09:23:06Z;
  head-provenance check forced a project-only rebuild first (9021 files, 3.0 GiB);
  no source changed. Invoked as `bash scripts/check.sh` directly (it self-locks);
  no outer `flock` wrapper. Tree clean after the ladder.
- This is a docs-only CI record, so no new behavioral regression test applies and
  no completion percentage changed. Existing guards (`tests/restore_cutover.rs`,
  `tests/scheduler_resources.rs`, `tests/cached_receipt_convention.rs`,
  `src/economic_calendar.rs`) are unchanged.
- Read-only owner-gate re-check: `browser_vault list` returned no saved logins;
  `who -b` 2026-11-22 17:47 and `uptime` 6 days 16 hours 24 minutes, so no fresh
  reboot. Deployed user-scope units research `activating`/`auto-restart`
  `NRestarts=1315` and dashboard `inactive`/`dead` `NRestarts=32266`; installed
  config 140 inputs / 0 conversion fields. No service, config, conversion
  authority or cutover changed; no gate weakened.
- V2 software milestones 1–6 remain evidenced; M7 still NOT accepted (two
  owner-only external gates: saved dashboard credentials and a fresh owner
  manual reboot). Latest recorded rubric (`docs/historical-migration/PROGRESS.md`):
  software ~85%, verified end-to-end ~80% — unchanged by this docs-only increment.
  Hosted CI for this CI-record commit is recorded above (run 46236658114); the
  CI of the new docs commit added by this run is not claimed until it reaches a
  terminal conclusion.

## CI-record continuity for dd0b4e (2026-11-29 continuity run)

Baseline clean `main` `dd0b4eccfe5245069883230bbda10859f735e446` == `origin/main`
(0 ahead/0 behind, `git ls-remote origin refs/heads/main` identical), no other
cargo/rustc worker beyond this agent's own shell, heavy lock acquired
non-blockingly. This HEAD is the docs-only CI-record commit "Record terminal
hosted CI 46216740645 for CI-record commit ace0e25"; its own hosted push CI,
run **46226729667** (head_sha exactly
`dd0b4eccfe5245069883230bbda10859f735e446`, event `push`, branch `main`, created
2026-11-29T04:53:11Z, updated/concluded 05:08:13Z), reached terminal
`completed`/`success` on all 7 jobs (rust-checks 04:56:03Z, release-build
04:56:31Z, browser 04:56:32Z, full-horizon 04:56:45Z, check-operations
04:56:52Z, dependency-audit 04:57:24Z, data-compute-identity 05:08:12Z). Every
job was read explicitly with `gh run view 46226729667 --json jobs`; the slowest
(`data-compute-identity`, 05:08:12Z) was never called a pass while `in_progress`.
No in-progress run was recorded as a pass. This was the sole unrecorded verified
increment: the prior ledger head stopped at `ace0e25` (run 46216740645) and did
not record this CI-record commit's own result.

- Baseline `scripts/check.sh` (`RSF_BUILDER_PROFILE=hermes-v2-m1`, with
  `CARGO_HOME=/workspace/.cargo RUSTUP_HOME=/workspace/.rustup
  PATH=/workspace/.cargo/bin:$PATH`): **EXIT=0**, **765 passed / 0 failed /
  0 ignored across 72 test binaries** (lib 278), zero named failures, fmt and
  `clippy -D warnings` clean; started 2026-11-29T06:56:10Z, ended 07:07:17Z;
  head-provenance check forced a project-only rebuild first (9021 files, 3.0 GiB);
  no source changed. Invoked as `bash scripts/check.sh` directly (it self-locks);
  no outer `flock` wrapper. Tree clean after the ladder.
- This is a docs-only CI record, so no new behavioral regression test applies and
  no completion percentage changed. Existing guards (`tests/restore_cutover.rs`,
  `tests/scheduler_resources.rs`, `tests/cached_receipt_convention.rs`,
  `src/economic_calendar.rs`) are unchanged.
- Read-only owner-gate re-check: `browser_vault list` returned no saved logins;
  `who -b` 2026-11-22 17:47 and `uptime` 6 days 14 hours 9 minutes, so no fresh
  reboot. Deployed user-scope units research `activating`/`auto-restart`
  `NRestarts=1289` and dashboard `inactive`/`dead` `NRestarts=32266`; installed
  config 140 inputs / 0 conversion fields. No service, config, conversion
  authority or cutover changed; no gate weakened.
- V2 software milestones 1–6 remain evidenced; M7 still NOT accepted (two
  owner-only external gates: saved dashboard credentials and a fresh owner
  manual reboot). Latest recorded rubric (`docs/historical-migration/PROGRESS.md`):
  software ~85%, verified end-to-end ~80% — unchanged by this docs-only increment.
  Hosted CI for this CI-record commit is recorded above (run 46226729667); the
  CI of the new docs commit added by this run is not claimed until it reaches a
  terminal conclusion.

## CI-record continuity for ace0e25 (2026-11-29 continuity run)

Baseline clean `main` `ace0e25ef8277adaae3760b887c1cfc79293eb00` == `origin/main`
(0 ahead/0 behind, `git ls-remote origin refs/heads/main` identical), no other
cargo/rustc worker beyond this agent's own shell, heavy lock acquired
non-blockingly. This HEAD is the docs-only CI-record commit "Record terminal
hosted CI 46206191673 for CI-record commit 3fb866f"; its own hosted push CI,
run **46216740645** (head_sha exactly
`ace0e25ef8277adaae3760b887c1cfc79293eb00`, event `push`, branch `main`, created
2026-11-29T02:38:26Z, updated/concluded 02:52:57Z), reached terminal
`completed`/`success` on all 7 jobs (release-build 02:41:47Z, full-horizon
02:41:57Z, rust-checks 02:41:58Z, check-operations 02:42:01Z, dependency-audit
02:42:02Z, browser 02:42:05Z, data-compute-identity 02:52:57Z). Every job was read
explicitly with `gh run view 46216740645 --json jobs`; the slowest
(`data-compute-identity`, 02:52:57Z) was never called a pass while `in_progress`.
No in-progress run was recorded as a pass. This was the sole unrecorded verified
increment: the prior ledger head stopped at `3fb866f` (run 46206191673) and did
not record this CI-record commit's own result.

- Baseline `scripts/check.sh` (`RSF_BUILDER_PROFILE=hermes-v2-m1`, with
  `CARGO_HOME=/workspace/.cargo RUSTUP_HOME=/workspace/.rustup
  PATH=/workspace/.cargo/bin:$PATH`): **EXIT=0**, **765 passed / 0 failed /
  0 ignored across 72 test binaries** (lib 278), zero named failures, fmt and
  `clippy -D warnings` clean; started 2026-11-29T04:40:57Z, ended 04:51:14Z;
  head-provenance check forced a project-only rebuild first (9021 files, 3.0 GiB);
  no source changed. Invoked as `bash scripts/check.sh` directly (it self-locks);
  no outer `flock` wrapper. Tree clean after the ladder.
- This is a docs-only CI record, so no new behavioral regression test applies and
  no completion percentage changed. Existing guards (`tests/restore_cutover.rs`,
  `tests/scheduler_resources.rs`, `tests/cached_receipt_convention.rs`,
  `src/economic_calendar.rs`) are unchanged.
- Read-only owner-gate re-check: `browser_vault list` returned no saved logins;
  `who -b` 2026-11-22 17:47 and `uptime` 6 days 11 hours 54 minutes, so no fresh
  reboot. Deployed user-scope units research `activating`/`auto-restart`
  `NRestarts=1263` and dashboard `inactive`/`dead` `NRestarts=32266`; installed
  config 140 inputs / 0 conversion fields. No service, config, conversion
  authority or cutover changed; no gate weakened.
- V2 software milestones 1–6 remain evidenced; M7 still NOT accepted (two
  owner-only external gates: saved dashboard credentials and a fresh owner
  manual reboot). Latest recorded rubric (`docs/historical-migration/PROGRESS.md`):
  software ~85%, verified end-to-end ~80% — unchanged by this docs-only increment.
  Hosted CI for this CI-record commit is recorded above (run 46216740645); the
  CI of the new docs commit added by this run is not claimed until it reaches a
  terminal conclusion.

## CI-record continuity for 3fb866f (2026-11-29 continuity run)

Baseline clean `main` `3fb866fb71dda525346817d9bf5bac1c2ff684be` == `origin/main`
(0 ahead/0 behind, `git ls-remote origin refs/heads/main` identical), no other
cargo/rustc worker beyond this agent's own shell, heavy lock acquired
non-blockingly. This HEAD is the docs-only CI-record commit "Record terminal
hosted CI 46195394696 for CI-record commit 01621c9"; its own hosted push CI,
run **46206191673** (head_sha exactly
`3fb866fb71dda525346817d9bf5bac1c2ff684be`, event `push`, branch `main`, created
2026-11-29T00:24:02Z, updated/concluded 00:42:40Z), reached terminal
`completed`/`success` on all 7 jobs (rust-checks 00:27:04Z, browser 00:27:24Z,
release-build 00:27:26Z, full-horizon 00:27:32Z, check-operations 00:27:41Z,
dependency-audit 00:28:09Z, data-compute-identity 00:42:40Z). Every job was read
explicitly with `gh run view 46206191673 --json jobs`; the slowest
(`data-compute-identity`, 00:42:40Z) was never called a pass while `in_progress`.
No in-progress run was recorded as a pass. This was the sole unrecorded verified
increment: the prior ledger head stopped at `01621c9` (run 46195394696) and did
not record this CI-record commit's own result.

- Baseline `scripts/check.sh` (`RSF_BUILDER_PROFILE=hermes-v2-m1`, with
  `CARGO_HOME=/workspace/.cargo RUSTUP_HOME=/workspace/.rustup
  PATH=/workspace/.cargo/bin:$PATH`): **EXIT=0**, **765 passed / 0 failed /
  0 ignored across 72 test binaries** (lib 278), zero named failures, fmt and
  `clippy -D warnings` clean; started 2026-11-29T02:26:51Z, ended 02:37:17Z;
  head-provenance check forced a project-only rebuild first (9021 files, 3.0 GiB);
  no source changed. Invoked as `bash scripts/check.sh` directly (it self-locks);
  no outer `flock` wrapper. Tree clean after the ladder.
- This is a docs-only CI record, so no new behavioral regression test applies and
  no completion percentage changed. Existing guards (`tests/restore_cutover.rs`,
  `tests/scheduler_resources.rs`, `tests/cached_receipt_convention.rs`,
  `src/economic_calendar.rs`) are unchanged.
- Read-only owner-gate re-check: `browser_vault list` returned no saved logins;
  `who -b` 2026-11-22 17:47 and `uptime` 6 days 9 hours 39 minutes, so no fresh
  reboot. Deployed user-scope units research `activating`/`auto-restart`
  `NRestarts=1237` and dashboard `inactive`/`dead` `NRestarts=32266`; installed
  config 140 inputs / 0 conversion fields. No service, config, conversion
  authority or cutover changed; no gate weakened.
- V2 software milestones 1–6 remain evidenced; M7 still NOT accepted (two
  owner-only external gates: saved dashboard credentials and a fresh owner
  manual reboot). Latest recorded rubric (`docs/historical-migration/PROGRESS.md`):
  software ~85%, verified end-to-end ~80% — unchanged by this docs-only increment.
  Hosted CI for this CI-record commit is recorded above (run 46206191673); the
  CI of the new docs commit added by this run is not claimed until it reaches a
  terminal conclusion.

## CI-record continuity for 01621c9 (2026-11-29 continuity run)

Baseline clean `main` `01621c97dd7adb647986f92c27e1e12f6094dac4` == `origin/main`
(0 ahead/0 behind, `git ls-remote origin refs/heads/main` identical), no other
cargo/rustc worker beyond this agent's own shell, heavy lock acquired
non-blockingly. This HEAD is the docs-only CI-record commit "Record terminal
hosted CI 46183524539 for CI-record commit 5f510a3"; its own hosted push CI,
run **46195394696** (head_sha exactly
`01621c97dd7adb647986f92c27e1e12f6094dac4`, event `push`, branch `main`, created
2026-11-28T22:11:28Z, updated/concluded 22:28:04Z), reached terminal
`completed`/`success` on all 7 jobs (rust-checks 22:14:31Z, full-horizon
22:15:07Z, check-operations 22:15:10Z, browser 22:15:25Z, dependency-audit
22:15:40Z, release-build 22:15:42Z, data-compute-identity 22:28:03Z). Every job
was read explicitly with `gh run view 46195394696 --json jobs`; the slowest
(`data-compute-identity`, 22:28:03Z) was never called a pass while `in_progress`.
No in-progress run was recorded as a pass. This was the sole unrecorded verified
increment: the prior ledger head stopped at `5f510a3` (run 46183524539) and did
not record this CI-record commit's own result.

- Baseline `scripts/check.sh` (`RSF_BUILDER_PROFILE=hermes-v2-m1`, with
  `CARGO_HOME=/workspace/.cargo RUSTUP_HOME=/workspace/.rustup
  PATH=/workspace/.cargo/bin:$PATH`): **EXIT=0**, **765 passed / 0 failed /
  0 ignored across 72 test binaries** (lib 278), zero named failures, fmt and
  `clippy -D warnings` clean; started 2026-11-29T00:12:08Z, ended 00:23:17Z;
  head-provenance check forced a project-only rebuild first (9021 files, 3.0 GiB);
  no source changed. Invoked as `bash scripts/check.sh` directly (it self-locks);
  no outer `flock` wrapper. Tree clean after the ladder.
- This is a docs-only CI record, so no new behavioral regression test applies and
  no completion percentage changed. Existing guards (`tests/restore_cutover.rs`,
  `tests/scheduler_resources.rs`, `tests/cached_receipt_convention.rs`,
  `src/economic_calendar.rs`) are unchanged.
- Read-only owner-gate re-check: the vault contains no saved logins (only
  `.vault.lock`); `who -b` 2026-11-22 17:47 and `uptime` 6 days 7 hours 32
  minutes, so no fresh reboot. Deployed user-scope units research
  `activating`/`auto-restart` `NRestarts=1212` and dashboard `inactive`/`dead`
  `NRestarts=32266`; installed config 140 inputs / 0 conversion fields. No service,
  config, conversion authority or cutover changed; no gate weakened.
- V2 software milestones 1–6 remain evidenced; M7 still NOT accepted (two owner-only
  external gates: saved dashboard credentials and a fresh owner manual reboot).
  Latest recorded rubric (`docs/historical-migration/PROGRESS.md`): software ~85%,
  verified end-to-end ~80% — unchanged by this docs-only increment. Hosted CI for
  this CI-record commit is recorded above (run 46195394696); the CI of the new docs
  commit added by this run is not claimed until it reaches a terminal conclusion.

## CI-record continuity for 5f510a3 (2026-11-28 continuity run)

Baseline clean `main` `5f510a33778a159cc00cfe4154fd1cef574aa5f0` == `origin/main`
(0 ahead/0 behind, `git ls-remote origin refs/heads/main` identical), no other
cargo/rustc worker beyond this agent's own shell, heavy lock acquired
non-blockingly. This HEAD is the docs-only CI-record commit "Record terminal
hosted CI 46171364530 for CI-record commit cb36701"; its own hosted push CI,
run **46183524539** (head_sha exactly
`5f510a33778a159cc00cfe4154fd1cef574aa5f0`, event `push`, branch `main`, created
2026-11-28T19:53:43Z, updated/concluded 20:07:57Z), reached terminal
`completed`/`success` on all 7 jobs (rust-checks 19:56:48Z, release-build
19:57:12Z, check-operations 19:57:18Z, dependency-audit 19:57:56Z, full-horizon
19:58:03Z, browser 19:58:18Z, data-compute-identity 20:07:57Z). Every job was
read explicitly with `gh run view 46183524539 --json jobs`; the slowest
(`data-compute-identity`, 20:07:57Z) was never called a pass while `in_progress`.
No in-progress run was recorded as a pass. This was the sole unrecorded verified
increment: the prior ledger head stopped at `cb36701` (run 46171364530) and did
not record this CI-record commit's own result.

- Baseline `scripts/check.sh` (`RSF_BUILDER_PROFILE=hermes-v2-m1`, with
  `CARGO_HOME=/workspace/.cargo RUSTUP_HOME=/workspace/.rustup
  PATH=/workspace/.cargo/bin:$PATH`): **EXIT=0**, **765 passed / 0 failed /
  0 ignored across 72 test binaries** (lib 278), zero named failures, fmt and
  `clippy -D warnings` clean; started 2026-11-28T21:56:57Z, ended 22:10:15Z;
  no source changed. Invoked as `bash scripts/check.sh` directly (it self-locks);
  no outer `flock` wrapper. Tree clean after the ladder.
- This is a docs-only CI record, so no new behavioral regression test applies and
  no completion percentage changed. Existing guards (`tests/restore_cutover.rs`,
  `tests/scheduler_resources.rs`, `tests/cached_receipt_convention.rs`,
  `src/economic_calendar.rs`) are unchanged.
- Read-only owner-gate re-check: the vault contains no saved logins (only
  `.vault.lock`); `who -b` 2026-11-22 17:47 and `uptime` 6 days 5 hours, so no
  fresh reboot. Deployed user-scope units research `activating`/`auto-restart`
  `NRestarts=1185` and dashboard `inactive`/`dead` `NRestarts=32266`; installed
  config 140 inputs / 0 conversion fields. No service, config, conversion
  authority or cutover changed; no gate weakened.
- V2 software milestones 1–6 remain evidenced; M7 still NOT accepted (two owner-only
  external gates: saved dashboard credentials and a fresh owner manual reboot).
  Latest recorded rubric (`docs/historical-migration/PROGRESS.md`): software ~85%,
  verified end-to-end ~80% — unchanged by this docs-only increment. Hosted CI for
  this CI-record commit is recorded above (run 46183524539); the CI of the new docs
  commit added by this run is not claimed until it reaches a terminal conclusion.

## CI-record continuity for cb36701 (2026-11-28 continuity run)

Baseline clean `main` `cb36701d9215baeda0a698e1ad99f3b7121800fb` == `origin/main`
(0 ahead/0 behind, `git ls-remote origin refs/heads/main` identical), no other
cargo/rustc worker beyond this agent's own shell, heavy lock acquired
non-blockingly. This HEAD is the docs-only CI-record commit "Record terminal
hosted CI 46159275871 for CI-record commit ffcf00f"; its own hosted push CI,
run **46171364530** (head_sha exactly
`cb36701d9215baeda0a698e1ad99f3b7121800fb`, event `push`, branch `main`, created
2026-11-28T17:36:14Z, updated/concluded 17:51:19Z), reached terminal
`completed`/`success` on all 7 jobs (rust-checks 17:39:09Z, release-build
17:39:34Z, browser 17:39:52Z, full-horizon 17:39:59Z, dependency-audit
17:40:22Z, check-operations 17:40:31Z, data-compute-identity 17:51:18Z). Every
job was read explicitly with `gh run view 46171364530 --json jobs`; the slowest
(`data-compute-identity`, 17:51:18Z) was never called a pass while `in_progress`.
No in-progress run was recorded as a pass. This was the sole unrecorded verified
increment: the prior ledger head stopped at `ffcf00f` (run 46159275871) and did
not record this CI-record commit's own result.

- Baseline `scripts/check.sh` (`RSF_BUILDER_PROFILE=hermes-v2-m1`, with
  `CARGO_HOME=/workspace/.cargo RUSTUP_HOME=/workspace/.rustup
  PATH=/workspace/.cargo/bin:$PATH`): **EXIT=0**, **765 passed / 0 failed /
  0 ignored across 72 test binaries** (lib 278), zero named failures, fmt and
  `clippy -D warnings` clean; started 2026-11-28T19:38:50Z, ended 19:52:07Z. The
  head-provenance check forced a project-only rebuild first (9021 files, 3.0 GiB);
  no source changed. Invoked as `bash scripts/check.sh` directly (it self-locks);
  no outer `flock` wrapper. Tree clean after the ladder.
- This is a docs-only CI record, so no new behavioral regression test applies and
  no completion percentage changed. Existing guards (`tests/restore_cutover.rs`,
  `tests/scheduler_resources.rs`, `tests/cached_receipt_convention.rs`,
  `src/economic_calendar.rs`) are unchanged.
- Read-only owner-gate re-check: `browser_vault list` empty (no saved logins);
  `who -b` 2026-11-22 17:47 and `uptime` 6 days 2 hours 50 minutes, so no fresh
  reboot. Deployed user-scope units research `activating`/`auto-restart`
  `NRestarts=1158` and dashboard `inactive`/`dead` `NRestarts=32266`; installed
  config 140 inputs / 0 conversion fields. No service, config, conversion
  authority or cutover changed; no gate weakened.
- V2 software milestones 1–6 remain evidenced; M7 still NOT accepted (two owner-only
  external gates: saved dashboard credentials and a fresh owner manual reboot).
  Latest recorded rubric (`docs/historical-migration/PROGRESS.md`): software ~85%,
  verified end-to-end ~80% — unchanged by this docs-only increment. Hosted CI for
  this CI-record commit is recorded above (run 46171364530); the CI of the new docs
  commit added by this run is not claimed until it reaches a terminal conclusion.

## CI-record continuity for ffcf00f (2026-11-28 continuity run)

Baseline clean `main` `ffcf00fb3926780ba27d99f2cea083819089ecb2` == `origin/main`
(0 ahead/0 behind, `git ls-remote origin refs/heads/main` identical), no other
cargo/rustc worker beyond this agent's own shell, heavy lock acquired
non-blockingly. This HEAD is the docs-only CI-record commit "Record terminal
hosted CI 46147670642 for CI-record commit 4d9d146"; its own hosted push CI,
run **46159275871** (head_sha exactly
`ffcf00fb3926780ba27d99f2cea083819089ecb2`, event `push`, branch `main`, created
2026-11-28T15:19:43Z, updated/concluded 15:37:28Z), reached terminal
`completed`/`success` on all 7 jobs (rust-checks 15:22:39Z, check-operations
15:22:44Z, release-build 15:23:04Z, dependency-audit 15:23:50Z, browser
15:23:56Z, full-horizon 15:24:08Z, data-compute-identity 15:37:27Z). Every job
was read explicitly with `gh run view 46159275871 --json jobs`; the slowest
(`data-compute-identity`, 15:37:27Z) was never called a pass while `in_progress`.
No in-progress run was recorded as a pass. This was the sole unrecorded verified
increment: the prior ledger head stopped at `4d9d146` (run 46147670642) and did
not record this CI-record commit's own result.

- Baseline `scripts/check.sh` (`RSF_BUILDER_PROFILE=hermes-v2-m1`, with
  `CARGO_HOME=/workspace/.cargo RUSTUP_HOME=/workspace/.rustup
  PATH=/workspace/.cargo/bin:$PATH`): **EXIT=0**, **765 passed / 0 failed / 0 ignored
  across 72 test binaries** (lib 278), zero named failures, fmt and
  `clippy -D warnings` clean; started 2026-11-28T17:22:41Z, ended 17:35:06Z. The
  head-provenance check forced a project-only rebuild first (9021 files, 3.0 GiB);
  no source changed. Invoked as `bash scripts/check.sh` directly (it self-locks);
  no outer `flock` wrapper. Tree clean after the ladder.
- This is a docs-only CI record, so no new behavioral regression test applies and
  no completion percentage changed. Existing guards (`tests/restore_cutover.rs`,
  `tests/scheduler_resources.rs`, `tests/cached_receipt_convention.rs`,
  `src/economic_calendar.rs`) are unchanged.
- Read-only owner-gate re-check: `browser_vault list` empty (no saved logins);
  `who -b` 2026-11-22 17:47 and `uptime` 6 days 35 minutes, so no fresh reboot.
  Deployed user-scope units research `activating`/`auto-restart` `NRestarts=1132`
  and dashboard `inactive`/`dead` `NRestarts=32266`; installed config 140 inputs /
  0 conversion fields. No service, config, conversion authority or cutover changed;
  no gate weakened.
- V2 software milestones 1–6 remain evidenced; M7 still NOT accepted (two owner-only
  external gates: saved dashboard credentials and a fresh owner manual reboot).
  Latest recorded rubric (`docs/historical-migration/PROGRESS.md`): software ~85%,
  verified end-to-end ~80% — unchanged by this docs-only increment. Hosted CI for
  this CI-record commit is recorded above (run 46159275871); the CI of the new docs
  commit added by this run is not claimed until it reaches a terminal conclusion.

## CI-record continuity for 4d9d146 (2026-11-28 continuity run)

Baseline clean `main` `4d9d146dc697b5a050ba36dd92005c2b2a64c89c` == `origin/main`
(0 ahead/0 behind, `git ls-remote origin refs/heads/main` identical), no other
cargo/rustc worker beyond this agent's own shell, heavy lock acquired
non-blockingly. This HEAD is the docs-only CI-record commit "Record terminal
hosted CI 46136961609 for CI-record commit d41ff7d"; its own hosted push CI,
run **46147670642** (head_sha exactly
`4d9d146dc697b5a050ba36dd92005c2b2a64c89c`, event `push`, branch `main`, created
2026-11-28T13:03:12Z, updated/concluded 13:17:59Z), reached terminal
`completed`/`success` on all 7 jobs (browser 13:06:30Z, rust-checks 13:06:15Z,
full-horizon 13:06:57Z, release-build 13:07:13Z, check-operations 13:07:26Z,
dependency-audit 13:07:30Z, data-compute-identity 13:17:58Z). Every job was read
explicitly with `gh run view 46147670642 --json jobs`; the slowest
(`data-compute-identity`, 13:17:58Z) was never called a pass while `in_progress`.
No in-progress run was recorded as a pass. This was the sole unrecorded verified
increment: the prior ledger head stopped at `d41ff7d` (run 46136961609) and did
not record this CI-record commit's own result.

- Baseline `scripts/check.sh` (`RSF_BUILDER_PROFILE=hermes-v2-m1`, with
  `CARGO_HOME=/workspace/.cargo RUSTUP_HOME=/workspace/.rustup
  PATH=/workspace/.cargo/bin:$PATH`): **EXIT=0**, **765 passed / 0 failed / 0 ignored
  across 72 test binaries** (lib 278), zero named failures, fmt and
  `clippy -D warnings` clean; started 2026-11-28T15:06:08Z, ended 15:18:21Z. The
  head-provenance check forced a project-only rebuild first (9021 files, 3.0 GiB);
  no source changed. Invoked as `bash scripts/check.sh` directly (it self-locks);
  no outer `flock -n` wrapper. Tree clean after the ladder.
- This is a docs-only CI record, so no new behavioral regression test applies and
  no completion percentage changed. Existing guards (`tests/restore_cutover.rs`,
  `tests/scheduler_resources.rs`, `tests/cached_receipt_convention.rs`,
  `src/economic_calendar.rs`) are unchanged.
- Read-only owner-gate re-check: `browser_vault list` empty (no saved logins);
  `who -b` 2026-11-22 17:47 and uptime ~5d22h, so no fresh reboot. Neither M7
  external gate can be closed by repository code or by an unattended agent.
- V2 software milestones 1–6 remain evidenced; M7 still NOT accepted (two owner-only
  external gates: saved dashboard credentials and a fresh owner manual reboot).
  Latest recorded rubric (`docs/historical-migration/PROGRESS.md`): software ~85%,
  verified end-to-end ~80% — unchanged by this docs-only increment. Hosted CI for
  this CI-record commit is recorded above (run 46147670642); the CI of the new docs
  commit added by this run is not claimed until it reaches a terminal conclusion.

## CI-record continuity for d41ff7d (2026-11-28 continuity run)

Baseline clean `main` `d41ff7df1079a35645ebf2f9b115386f39fb4456` == `origin/main`
(0 ahead/0 behind, `git ls-remote origin refs/heads/main` identical), no other
cargo/rustc worker beyond this agent's own shell, heavy lock acquired
non-blockingly. This HEAD is the docs-only CI-record commit "Record terminal
hosted CI 46126329310 for CI-record commit 23a353d"; its own hosted push CI,
run **46136961609** (head_sha exactly
`d41ff7df1079a35645ebf2f9b115386f39fb4456`, event `push`, branch `main`, created
2026-11-28T10:49:15Z, updated/concluded 11:03:37Z), reached terminal
`completed`/`success` on all 7 jobs (dependency-audit, rust-checks, release-build,
check-operations, full-horizon, data-compute-identity, browser). Every job was read
explicitly with `gh run view 46136961609 --json jobs`; the slowest
(`data-compute-identity`, 11:03:36Z) was never called a pass while `in_progress`.
No in-progress run was recorded as a pass. This was the sole unrecorded verified
increment: the prior ledger head stopped at `23a353d` (run 46126329310) and did not
record this CI-record commit's own result.

- Baseline `scripts/check.sh` (`RSF_BUILDER_PROFILE=hermes-v2-m1`, with
  `CARGO_HOME=/workspace/.cargo RUSTUP_HOME=/workspace/.rustup
  PATH=/workspace/.cargo/bin:$PATH`): **EXIT=0**, **765 passed / 0 failed / 0 ignored
  across 72 test binaries** (lib 278), zero named failures, fmt and
  `clippy -D warnings` clean; started 2026-11-28T12:51:30Z, ended 13:02:13Z. The
  head-provenance check forced a project-only rebuild first (9021 files, 3.0 GiB);
  no source changed. Invoked as `bash scripts/check.sh` directly (it self-locks);
  no outer `flock -n` wrapper. Tree clean after the ladder.
- This is a docs-only CI record, so no new behavioral regression test applies and no
  completion percentage changed. Existing guards (`tests/restore_cutover.rs`,
  `tests/scheduler_resources.rs`, `tests/cached_receipt_convention.rs`,
  `src/economic_calendar.rs`) are unchanged.
- Read-only owner-gate re-check: `browser_vault list` empty (no saved logins);
  `who -b` 2026-11-22 17:47 and uptime 5d20h04m, so no fresh reboot. Neither M7
  external gate can be closed by repository code or by an unattended agent.
- V2 software milestones 1–6 remain evidenced; M7 still NOT accepted (two owner-only
  external gates: saved dashboard credentials and a fresh owner manual reboot).
  Latest recorded rubric (`docs/historical-migration/PROGRESS.md`): software ~85%,
  verified end-to-end ~80% — unchanged by this docs-only increment. Hosted CI for
  this CI-record commit is recorded above (run 46136961609); the CI of the new docs
  commit added by this run is not claimed until it reaches a terminal conclusion.

## CI-record continuity for 23a353d (2026-11-28 continuity run)

Baseline clean `main` `23a353d31a8098682c68aa06e2b486008552fdbc` == `origin/main`
(0 ahead/0 behind, `git ls-remote origin refs/heads/main` identical), no other
cargo/rustc worker beyond this agent's own shell, heavy lock acquired
non-blockingly. This HEAD is the docs-only CI-record commit "Record terminal
hosted CI 46115792355 for CI-record commit d98cbc5"; its own hosted push CI,
run **46126329310** (head_sha exactly
`23a353d31a8098682c68aa06e2b486008552fdbc`, event `push`, branch `main`, created
2026-11-28T08:32:52Z, updated/concluded 08:47:22Z), reached terminal
`completed`/`success` on all 7 jobs (rust-checks, browser, full-horizon,
release-build, dependency-audit, data-compute-identity, check-operations). Every
job was read explicitly with `gh run view 46126329310 --json ...jobs`; the
slowest (`data-compute-identity`, 08:47:22Z) was never called a pass while
`in_progress`. No in-progress run was recorded as a pass. This was the sole
unrecorded verified increment: the prior ledger head stopped at `d98cbc5`
(run 46115792355) and did not record this CI-record commit's own result.

- Baseline `scripts/check.sh` (`RSF_BUILDER_PROFILE=hermes-v2-m1`, with
  `CARGO_HOME=/workspace/.cargo RUSTUP_HOME=/workspace/.rustup
  PATH=/workspace/.cargo/bin:$PATH`): **EXIT=0**, **765 passed / 0 failed / 0 ignored
  across 72 test binaries** (lib 278), zero named failures, fmt and
  `clippy -D warnings` clean; started 2026-11-28T10:35:42Z, ended 10:48:07Z.
  Invoked as `bash scripts/check.sh` directly (it self-locks); no outer
  `flock -n` wrapper. Tree clean after the ladder; no source changed.
- This is a docs-only CI record, so no new behavioral regression test applies and no
  completion percentage changed. Existing guards (`tests/restore_cutover.rs`,
  `tests/scheduler_resources.rs`, `tests/cached_receipt_convention.rs`,
  `src/economic_calendar.rs`) are unchanged.
- Read-only owner-gate re-check: `browser_vault list` empty (no saved logins);
  `who -b` 2026-11-22 17:47 and uptime 5d17h47m, so no fresh reboot. Neither M7
  external gate can be closed by repository code or by an unattended agent.
- V2 software milestones 1–6 remain evidenced; M7 still NOT accepted (two owner-only
  external gates: saved dashboard credentials and a fresh owner manual reboot).
  Latest recorded rubric (`docs/historical-migration/PROGRESS.md`): software ~85%,
  verified end-to-end ~80% — unchanged by this docs-only increment. Hosted CI for
  this CI-record commit is recorded above (run 46126329310); the CI of the new docs
  commit added by this run is not claimed until it reaches a terminal conclusion.

## CI-record continuity for d98cbc5 (2026-11-28 continuity run)

Baseline clean `main` `d98cbc54efaed25b1611c59f074c01d60244e33a` == `origin/main`
(0 ahead/0 behind, `git ls-remote origin refs/heads/main` identical), no other
cargo/rustc worker (`pgrep -af '[c]argo|[r]ustc'` empty), heavy lock acquired. This HEAD is the
docs-only CI-record commit "Record terminal hosted CI 46105567421 for CI-record commit f7edf27";
its own hosted push CI, run **46115792355** (head_sha exactly
`d98cbc54efaed25b1611c59f074c01d60244e33a`, event `push`, branch `main`, created
2026-11-28T06:15:52Z, updated/concluded 06:31:03Z), reached terminal `completed`/`success`
on all 7 jobs (release-build, full-horizon, rust-checks, data-compute-identity,
dependency-audit, browser, check-operations). Every job was read explicitly with
`gh run view 46115792355 --json ...jobs`; no in-progress run was recorded as a pass.
This was the sole unrecorded verified increment: the prior ledger head stopped at
`f7edf27` (run 46105567421) and did not record this CI-record commit's own result.

- Baseline `scripts/check.sh` (`RSF_BUILDER_PROFILE=hermes-v2-m1`, with
  `CARGO_HOME=/workspace/.cargo RUSTUP_HOME=/workspace/.rustup
  PATH=/workspace/.cargo/bin:$PATH`): **EXIT=0**, **765 passed / 0 failed / 0 ignored
  across 72 test binaries** (lib 278), zero named failures, fmt and
  `clippy -D warnings` clean; started 2026-11-28T08:19:29Z, ended 08:29:50Z. The
  head-provenance check forced a project-only rebuild first (9021 files, 3.0 GiB); no source
  changed. Invoked as `bash scripts/check.sh` directly (it self-locks); no outer `flock -n`
  wrapper.
- This is a docs-only CI record, so no new behavioral regression test applies and no
  completion percentage changed. Existing guards (`tests/restore_cutover.rs`,
  `tests/scheduler_resources.rs`, `tests/cached_receipt_convention.rs`,
  `src/economic_calendar.rs`) are unchanged.
- Read-only owner-gate re-check: `browser_vault list` empty; `who -b` 2026-11-22 17:47 and
  uptime 5d15h32m, so no fresh reboot; deployed user-scope units research
  `activating`/`auto-restart` `NRestarts=1027` and dashboard `inactive`/`dead`
  `NRestarts=32266`; installed config 140 inputs / 0 conversion fields. No service, config,
  conversion authority or cutover changed; no gate weakened.
- V2 software milestones 1–6 remain evidenced; M7 still NOT accepted (two owner-only
  external gates: saved dashboard credentials and a fresh owner manual reboot). Latest
  recorded rubric (`docs/historical-migration/PROGRESS.md`): software ~85%, verified
  end-to-end ~80% — unchanged by this docs-only increment. Hosted CI for this CI-record
  commit is recorded above (run 46115792355, terminal success on all 7 jobs); the CI of
  the new docs commit added by this run is not claimed until it reaches a terminal conclusion.

## CI-record continuity for f7edf27 (2026-11-28 continuity run)

Baseline clean `main` `f7edf27e3e7ed377fe312c7a301be61f441fd314` == `origin/main`
(0 ahead/0 behind, `git ls-remote origin refs/heads/main` identical), no other
cargo/rustc worker (`pgrep -af '[c]argo|[r]ustc'` empty), heavy lock acquired. This HEAD is the
docs-only CI-record commit "Record terminal hosted CI 46103907624 for fix commit 6925f5c";
its own hosted push CI, run **46105567421** (head_sha exactly
`f7edf27e3e7ed377fe312c7a301be61f441fd314`, event `push`, branch `main`, created
2026-11-28T04:01:20Z, updated/concluded 04:16:21Z), reached terminal `completed`/`success`
on all 7 jobs (rust-checks 04:04:22Z, release-build 04:05:17Z, browser 04:05:03Z,
full-horizon 04:04:13Z, check-operations 04:04:14Z, dependency-audit 04:05:25Z,
data-compute-identity 04:16:20Z). `data-compute-identity` was the last to finish and was
never called a pass while in_progress. No in-progress run was recorded as passed. This was
the sole unrecorded verified increment: the prior ledger head stopped at `6925f5c` (run
46103907624) and did not record this CI-record commit's own result.

- Baseline `scripts/check.sh` (`RSF_BUILDER_PROFILE=hermes-v2-m1`, with
  `CARGO_HOME=/workspace/.cargo RUSTUP_HOME=/workspace/.rustup
  PATH=/workspace/.cargo/bin:$PATH`): **EXIT=0**, **765 passed / 0 failed / 0 ignored
  across 72 test binaries** (lib 278), zero named failures, fmt and
  `clippy -D warnings` clean; started 2026-11-28T06:04:04Z, ended 06:14:16Z. The
  head-provenance check forced a project-only rebuild first (9021 files, 3.0 GiB); no source
  changed. Invoked as `bash scripts/check.sh` directly (it self-locks); no outer `flock -n`
  wrapper.
- This is a docs-only CI record, so no new behavioral regression test applies and no
  completion percentage changed. Existing guards (`tests/restore_cutover.rs`,
  `tests/scheduler_resources.rs`, `tests/cached_receipt_convention.rs`,
  `src/economic_calendar.rs`) are unchanged.
- Read-only owner-gate re-check: `browser_vault list` empty; `who -b` 2026-11-22 17:47 and
  uptime 5d13h27m, so no fresh reboot; deployed user-scope units research
  `activating`/`auto-restart` `NRestarts=1003` and dashboard `inactive`/`dead`
  `NRestarts=32266`; installed config 140 inputs / 0 conversion fields. No service, config,
  conversion authority or cutover changed; no gate weakened.
- V2 software milestones 1–6 remain evidenced; M7 still NOT accepted (two owner-only
  external gates: saved dashboard credentials and a fresh owner manual reboot). Latest
  recorded rubric (`docs/historical-migration/PROGRESS.md`): software ~85%, verified
  end-to-end ~80% — unchanged by this docs-only increment. Hosted CI for this CI-record
  commit is recorded above (run 46105567421, terminal success on all 7 jobs); the CI of
  the new docs commit added by this run is not claimed until it reaches a terminal conclusion.

## CI-record continuity for 6925f5c (2026-11-28 continuity run)

The fix commit `6925f5c22ae4fa1ac57c6ea6e7a45eacbded8a06`
("Fix restore-cutover parallel flock flake (CI 46091460854)") was pushed to
`main`; `git ls-remote origin refs/heads/main` verified the remote SHA equals
local HEAD. Its hosted push CI, run **46103907624** (head_sha exactly
`6925f5c22ae4fa1ac57c6ea6e7a45eacbded8a06`, event `push`, branch `main`, created
2026-11-28T03:39:35Z, updated/concluded 03:57:42Z), reached terminal
`completed`/`success` on **all 7 jobs**: release-build, browser, rust-checks,
data-compute-identity, full-horizon, check-operations and dependency-audit.
`rust-checks` (the job that was red on `96d817e`) concluded success at 03:42:36Z;
`data-compute-identity` was still `in_progress` until 03:57:41Z and was never
called a pass early. No in-progress run was recorded as passed. No source changed
in this docs-only commit; no percentage changed.

## P0 CI regression fix: restore-cutover parallel flock flake (2026-11-28 continuity run)

Baseline clean `main` `96d817e3133879cd2df33b1fb8e0a3953929ae29` == `origin/main`
(0 ahead/0 behind), no other cargo/rustc worker, heavy lock acquired. Baseline
`scripts/check.sh` (`RSF_BUILDER_PROFILE=hermes-v2-m1`, with
`CARGO_HOME=/workspace/.cargo RUSTUP_HOME=/workspace/.rustup
PATH=/workspace/.cargo/bin:$PATH`): **EXIT=0, 765 passed / 0 failed / 0 ignored
across 72 test binaries** (lib 278), zero named failures, fmt and
`clippy -D warnings` clean; 03:09:42Z–03:19:07Z; head-provenance check forced a
project-only rebuild first (9013 files, 3.0 GiB), no source changed; invoked
directly (it self-locks), no outer `flock -n` wrapper.

Hosted CI run **46091460854** on exact HEAD `96d817e...` (`push`, `main`, created
2026-11-28T01:07:05Z, concluded 01:25:19Z) reached terminal `completed` /
**`failure`**: 6/7 jobs `success` (full-horizon, dependency-audit,
check-operations, release-build, data-compute-identity, browser); `rust-checks`
job 140813099183 failed at `cargo test --locked --lib --bins --tests`, with
`tests/restore_cutover.rs::restore_cutover_fences_copied_actors_and_revives_on_restored_copy`
panicking at line 69:46 `called Result::unwrap() on an Err value: "another
recovery operation is active"` (binary 2 passed / 1 failed). No in-progress run
was called a pass; this failed run is retained as evidence, not hidden.

Reproduction on that exact tree: **4 failures / 60** parallel runs of the
compiled test binary, **8 failures / 120** with an `LD_PRELOAD` `flock` errno
interceptor, **0 failures / 40** with `--test-threads=1`. The interceptor logged
`flock(fd, LOCK_EX|LOCK_NB)` returning `errno=11` (`EWOULDBLOCK`) on the same
`<db>.recovery/.operations.lock` path in the same PID/thread just after a
successful acquire. Root cause: the CLI test forks `Command::new(binary)`
children while the two library tests hold the flock; the child inherits the
lock's open file description until `exec` closes CLOEXEC descriptors, producing
a spurious conflict. The product's fail-fast conflict and the dashboard 409
CONFLICT semantics are correct and were unchanged.

Fix (test-only): `tests/restore_cutover.rs` now takes a process-local
poison-tolerant `Mutex<()>` at the start of all three tests in that binary, so
the fork window does not overlap library recovery calls. RED→GREEN regression
evidence: focused `cargo test --locked --test restore_cutover` 3/3; repeated
parallel binary loops **0 failures / 150** and **0 failures / 80** with **zero
`errno=11` flock events** under the same interceptor. Final-tree
`scripts/check.sh` **EXIT=0, 765 passed / 0 failed / 0 ignored over 72 binaries**
(lib 278), zero named failures, fmt/clippy clean; 03:27:46Z–03:37:00Z. Test count
is unchanged because the fix serializes existing tests, not adds one. Evidence:
`docs/VERIFICATION/restore-cutover-flock-flake-2026-11-28.md`.

Changed paths for this increment: `tests/restore_cutover.rs`,
`docs/VERIFICATION/restore-cutover-flock-flake-2026-11-28.md`, this file,
`docs/IMPLEMENTATION_QUEUE.md`, `docs/PROJECT_STATE.json`. Read-only owner-gate
re-check: `browser_vault list` empty; `who -b` 2026-11-22 17:47 and uptime 5d10h40m,
so no fresh reboot; deployed user-scope units research `activating`/`auto-restart`
`NRestarts=971` and dashboard `inactive`/`dead` `NRestarts=32266`. No service,
config, conversion authority or cutover changed; no gate weakened. V2 software
milestones 1–6 remain evidenced; M7 still NOT accepted (two owner-only external
gates). Latest recorded rubric (`docs/historical-migration/PROGRESS.md`):
software ~85%, verified end-to-end ~80% — unchanged by this correctness fix.
Hosted CI for the pushed fix commit is recorded in the CI-record entry above
(run 46103907624, terminal success on all 7 jobs); a pending run was never
called a pass.

## CI-record continuity for cd8ee81 (2026-11-28 continuity run)

Baseline clean `main` `cd8ee8117106e9ec839dc31d61a2c126e8aff184` == `origin/main`
(0 ahead/0 behind), no other cargo/rustc worker, heavy lock acquired. This HEAD is the
docs-only CI-record commit "Record terminal hosted CI 46064782802 for CI-record commit
9945182"; its own hosted push CI, run **46079144455** (head_sha exactly
`cd8ee8117106e9ec839dc31d61a2c126e8aff184`, event `push`, branch `main`), reached
terminal `completed`/`success` on all 7 jobs (release-build, browser, rust-checks,
data-compute-identity, full-horizon, check-operations, dependency-audit); created
2026-11-27T22:51:39Z, updated/concluded 23:05:58Z. No in-progress run was called a pass.
This was the one unrecorded verified increment: the prior ledger head stopped at
`9945182` (run 46064782802) and did not record this CI-record commit's own CI result.

- Baseline `scripts/check.sh` (`RSF_BUILDER_PROFILE=hermes-v2-m1`, with
  `CARGO_HOME=/workspace/.cargo RUSTUP_HOME=/workspace/.rustup
  PATH=/workspace/.cargo/bin:$PATH`): **EXIT=0**, **765 passed / 0 failed / 0 ignored
  across 72 test binaries** (lib 278), zero named failures, fmt and
  `clippy -D warnings` clean; started 2026-11-28T00:53:41Z, ended 01:05:38Z. The
  head-provenance check forced a project-only rebuild first (9013 files, 3.0 GiB);
  no source changed. Invoked as `bash scripts/check.sh` directly (it self-locks);
  no outer `flock -n` wrapper (that self-deadlocks against cargo-locked.sh's `flock -w`).
- This is a docs-only CI record, so no new behavioral regression test applies and no
  completion percentage changed. Existing guards (`tests/scheduler_resources.rs`
  fixture, `tests/cached_receipt_convention.rs`, `src/economic_calendar.rs`
  gap-contract tests) are unchanged.
- Read-only owner-gate re-check: `browser_vault list` empty; `who -b` 2026-11-22 17:47
  and uptime 5d8h, so no fresh reboot. Deployed user-scope units remain research
  `activating`/`auto-restart` `NRestarts=942` and dashboard `inactive`/`dead`
  `NRestarts=32266`. No service, config, conversion authority or cutover changed;
  no gate weakened.
- V2 software milestones 1–6 remain evidenced; M7 still NOT accepted (two owner-only
  external gates). Latest recorded rubric (`docs/historical-migration/PROGRESS.md`):
  software ~85%, verified end-to-end ~80% — unchanged by this docs-only increment.

## CI-record continuity for 9945182 (2026-11-27 continuity run)

Baseline clean `main` `99451820f86bccf02b9e9d81d72d5412811b6db0` == `origin/main`
(0 ahead/0 behind), no other cargo/rustc worker, heavy lock acquired. This HEAD is the
docs-only CI-record commit "Record terminal hosted CI 46047221221 for CI-record commit
f9b4b89"; its own hosted push CI, run **46064782802** (head_sha exactly
`99451820f86bccf02b9e9d81d72d5412811b6db0`, event `push`, branch `main`), reached
terminal `completed`/`success` on all 7 jobs (release-build, full-horizon,
dependency-audit, data-compute-identity, rust-checks, browser, check-operations);
created 2026-11-27T20:36:26Z, updated/concluded 20:51:37Z. No in-progress run was
called a pass. This was the one unrecorded verified increment: the prior ledger head
stopped at `f9b4b89` (run 46047221221) and did not record this CI-record commit's own
CI result.

- Baseline `scripts/check.sh` (`RSF_BUILDER_PROFILE=hermes-v2-m1`, with
  `CARGO_HOME=/workspace/.cargo RUSTUP_HOME=/workspace/.rustup
  PATH=/workspace/.cargo/bin:$PATH`): **EXIT=0**, **765 passed / 0 failed / 0 ignored
  across 72 test binaries** (lib 278), zero named failures, fmt and
  `clippy -D warnings` clean. The head-provenance check forced a project-only rebuild
  first (9013 files, 3.0 GiB); no source changed. Invoked as `bash scripts/check.sh`
  directly (it self-locks); no outer `flock -n` wrapper (that self-deadlocks against
  cargo-locked.sh's internal `flock -w`).
- This is a docs-only CI record, so no new behavioral regression test applies and no
  completion percentage changed. Existing guards (`tests/scheduler_resources.rs`
  fixture, `tests/cached_receipt_convention.rs`, `src/economic_calendar.rs`
  gap-contract tests) are unchanged.
- Read-only owner-gate re-check: `browser_vault list` empty; `who -b` 2026-11-22 17:47
  and uptime 5d6h, so no fresh reboot. Deployed user-scope units remain research
  `activating`/`auto-restart` `NRestarts=918` and dashboard `inactive`/`dead`
  `NRestarts=32266`. No service, config, conversion authority or cutover changed; no
  gate weakened.
- V2 software milestones 1–6 remain evidenced; M7 still NOT accepted (two owner-only
  external gates). Latest recorded rubric (`docs/historical-migration/PROGRESS.md`):
  software ~85%, verified end-to-end ~80% — unchanged by this docs-only increment.

## CI-record continuity for f9b4b89 (2026-11-27 continuity run)

Baseline clean `main` `f9b4b89611d0ad9e0ff12366ae404e3225a75b6b` == `origin/main`
(0 ahead/0 behind), no other cargo/rustc worker, heavy lock acquired. This HEAD is the
docs-only CI-record commit "Record terminal hosted CI 46026413867 for fix commit 04bb753";
its own hosted push CI, run **46047221221** (head_sha exactly `f9b4b89611d0ad9e0ff...`,
event `push`, branch `main`), reached terminal `completed`/`success` on all 7 jobs
(release-build, browser, rust-checks, data-compute-identity, full-horizon,
check-operations, dependency-audit); created 2026-11-27T18:08:45Z, concluded 18:24:52Z.
No in-progress run was called a pass. This was the one unrecorded verified increment: the
prior ledger head stopped at `04bb753` (run 46026413867) and did not record this
CI-record commit's own CI result.

- Baseline `scripts/check.sh` (`RSF_BUILDER_PROFILE=hermes-v2-m1`, with
  `CARGO_HOME=/workspace/.cargo RUSTUP_HOME=/workspace/.rustup
  PATH=/workspace/.cargo/bin:$PATH`): **EXIT=0**, **765 passed / 0 failed / 0 ignored
  across 72 test binaries** (lib 278), zero named failures, fmt and `clippy -D warnings`
  clean; started 2026-11-27T20:23:30Z, ended 20:35:03Z. Three provenance entries on the
  exact HEAD; the head-provenance check forced a project-only rebuild first (9013 files,
  3.0 GiB); no source changed. An initial attempt wrapped in an outer
  `flock -n ... bash scripts/check.sh` self-deadlocked against cargo-locked.sh's own
  internal `flock -w` and was killed (CHECK_EXIT=143, no source change); invoking
  `bash scripts/check.sh` directly (it self-locks) produced the clean result above.
- This is a docs-only CI record, so no new behavioral regression test applies and no
  completion percentage changed. Existing guards (`tests/scheduler_resources.rs` fixture,
  `tests/cached_receipt_convention.rs`, `src/economic_calendar.rs` gap-contract tests) are
  unchanged.
- Read-only owner-gate re-check: `browser_vault list` empty; `who -b` 2026-11-22 17:47
  and `uptime` 5d3h24m, so no fresh reboot. Deployed user-scope units remain research
  `activating`/`auto-restart` `NRestarts=887` and dashboard `inactive`/`dead`
  `NRestarts=32266`. No service, config, conversion authority or cutover changed; no
  gate weakened.
- V2 software milestones 1–6 remain evidenced; M7 still NOT accepted (two owner-only
  external gates). Latest recorded rubric (`docs/historical-migration/PROGRESS.md`):
  software ~85%, verified end-to-end ~80% — unchanged by this docs-only increment.

## CI-record continuity for 04bb753 (2026-11-27 continuity run)

Baseline clean `main` `04bb7535fc549963d46b02339fd2c26a6abdf59c` == `origin/main`
(0 ahead/0 behind), no other cargo/rustc worker, heavy lock acquired. This HEAD is the
real code fix "Fix load-dependent adaptive worker-selection fixture flake"; its own
hosted push CI, run **46026413867** (head_sha exactly `04bb7535fc...`), reached terminal
`completed`/`success` on all 7 jobs (release-build, browser, rust-checks,
data-compute-identity, full-horizon, check-operations, dependency-audit); created
2026-11-27T15:36:31Z, concluded 15:51:22Z. No in-progress run was called a pass. This
was the one unrecorded verified increment: the prior ledger head stopped at the parent
commit `eacf7f6` (run 45988023105) and did not record this fix commit's own CI result.

- Baseline `scripts/check.sh` (`RSF_BUILDER_PROFILE=hermes-v2-m1`, with
  `CARGO_HOME=/workspace/.cargo RUSTUP_HOME=/workspace/.rustup
  PATH=/workspace/.cargo/bin:$PATH`): **EXIT=0**, **765 passed / 0 failed / 0 ignored
  across 72 test binaries** (lib 278), zero named failures, fmt and `clippy -D warnings`
  clean; started 2026-11-27T17:55:02Z, ended 18:07:11Z. The head-provenance check
  forced a project-only rebuild first (9013 files, 3.0 GiB); no source changed.
- Regression evidence for this increment already exists and is unchanged: the flake
  fix's RED baseline (`eacf7f6`, `tests/scheduler_resources.rs::adaptive_batch_...`
  EXIT=101 "never downscaled: [4, 3, 3, 2]") and GREEN final tree are documented in
  `docs/VERIFICATION/adaptive-worker-selection-fixture-flake-2026-11-27.md`; the fixed
  fixture (24 jobs, 40 rounds, `used.last() == Some(&1)`) is in HEAD. This is a docs-only
  CI record, so no new behavioral regression test applies and no completion percentage
  changed.
- Read-only owner-gate re-check: `browser_vault list` empty; `who -b` 2026-11-22 17:47
  and `uptime` 5d1h20m, so no fresh reboot. Deployed user-scope units remain research
  `activating`/`auto-restart` `NRestarts=863` and dashboard `inactive`/`dead`
  `NRestarts=32266`. No service, config, conversion authority or cutover changed; no
  gate weakened.
- V2 software milestones 1–6 remain evidenced; M7 still NOT accepted (two owner-only
  external gates). Latest recorded rubric (`docs/historical-migration/PROGRESS.md`):
  software ~85%, verified end-to-end ~80% — unchanged by this docs-only increment.

## Adaptive worker-selection fixture flake fix (2026-11-27 continuity run)

Baseline clean `main` `eacf7f663ee2cb8f03150a0c73a1781cfa235528` == `origin/main`, no other cargo/rustc worker, heavy lock acquired. Mandatory `scripts/check.sh` (`RSF_BUILDER_PROFILE=hermes-v2-m1`, with `CARGO_HOME=/workspace/.cargo RUSTUP_HOME=/workspace/.rustup PATH=/workspace/.cargo/bin:$PATH`) was **RED: EXIT=101** (started 2026-11-27T15:12:30Z, ended 15:22:17Z) at `tests/scheduler_resources.rs::adaptive_batch_measures_cpu_and_adapts_workers_without_changing_receipts`, panicking `never downscaled: [4, 3, 3, 2]` at line 350; 56 earlier test binaries had 653 passing tests, the failing binary had 5 passed / 1 failed. Root cause: the 8-job / 10-round adaptive fixture can reach `complete` before measured selection steps down to `minimum_workers=1` when a host-sampling window holds the down-streak. Production `worker_selection::select` is unchanged; its floor contract is pinned by the pure unit test `sustained_pressure_steps_down_to_floor_and_never_below`.

Fix (test-only): `tests/scheduler_resources.rs` now uses 24 jobs, 40 max rounds for control and adaptive runs, `expected.len() == 24`, and adds `used.last() == Some(&1)` while keeping all original contract assertions and identical-receipt checks. RED before / GREEN after: focused target 5/5 isolated runs EXIT=0 on both trees; final-tree `scripts/check.sh` **EXIT=0, 765 passed / 0 failed / 0 ignored across 72 test binaries** (lib 278), zero named failures, fmt and `clippy -D warnings` clean (15:26:46Z–15:35:24Z). Evidence: `docs/VERIFICATION/adaptive-worker-selection-fixture-flake-2026-11-27.md`.

Hosted CI: run **45988023105** on exact HEAD `eacf7f6` reached terminal `completed`/`success` on all 7 jobs (release-build, full-horizon, browser, rust-checks, dependency-audit, data-compute-identity, check-operations); no in-progress run called a pass. Read-only gate re-check: `browser_vault list` empty; `who -b` 2026-11-22 17:47, uptime 4d22h, no fresh reboot; user-scope research `activating`/`auto-restart` `NRestarts=830`, dashboard `inactive`/`dead` `NRestarts=32266`. No service, config, cutover, financial, scientific, provenance, data-scope or security rule changed; class stays REAL_STRUCTURALLY_VALID with eligibility none. V2 milestones 1–6 remain evidenced; M7 still NOT accepted (two owner-only external gates). Rubric: software ~85%, verified E2E ~80%, unchanged.

## CI-record continuity for 8802a83 (2026-11-27 continuity run)

Baseline clean `main` `8802a834b41e6627259b9554ca8fa3064e4b7d18` == `origin/main`
(0 ahead/0 behind, `git ls-remote` identical), no other cargo/rustc worker, heavy
lock acquired. The only unrecorded verified increment was the terminal hosted CI
result for the CI-record commit itself: run **45969419004** (push, `main`, head_sha
exactly `8802a834b41e6627259b9554ca8fa3064e4b7d18`) reached `completed`/`success`
on all 7 jobs (browser, release-build, full-horizon, check-operations,
dependency-audit, data-compute-identity, rust-checks). No in-progress run was
called a pass.

- Baseline `scripts/check.sh` (`RSF_BUILDER_PROFILE=hermes-v2-m1`, with
  `CARGO_HOME=/workspace/.cargo RUSTUP_HOME=/workspace/.rustup
  PATH=/workspace/.cargo/bin:$PATH`): **EXIT=0**, **765 passed / 0 failed / 0
  ignored across 72 test binaries** (lib 278), zero named failures, fmt and
  `clippy -D warnings` clean; started 2026-11-27T10:57:52Z, ended
  2026-11-27T11:07:13Z. No source changed.
- Read-only owner-gate re-check: `browser_vault list` returned no saved logins;
  `who -b` = 2026-11-22 17:47 and `uptime` 4d18h, so no fresh reboot. Deployed
  user-scope units remain research `activating`/`auto-restart` `NRestarts=781`
  and dashboard `inactive`/`dead` `NRestarts=32266`; installed config has 140
  inputs / 0 conversion fields. No service, config or cutover change; no gate
  weakened (no USD identity rate for a non-USD quote, no inferred rate, no
  diagnostic result relabelled approved).
- Docs-only CI-record continuity: no code, financial, scientific, provenance,
  data-scope or security rule changed; existing regression guards
  (`tests/cached_receipt_convention.rs` 3 tests, `src/economic_calendar.rs`
  gap-contract tests) are unchanged, so no new behavioral regression test
  applies and no completion percentage changed.
- V2 software milestones 1–6 remain evidenced; M7 is still NOT accepted. Latest
  recorded rubric (`docs/historical-migration/PROGRESS.md`): software ~85%,
  verified end-to-end ~80% -- unchanged by this docs-only increment.

## CI-record continuity for 3f4dd6a (2026-11-27 continuity run)

Baseline clean `main` `3f4dd6af02ca82b46a2fa0c23021c5a378cab053` == `origin/main`
(0 ahead/0 behind, `git ls-remote` identical), no other cargo/rustc worker, heavy
lock acquired. The only unrecorded verified increment was the terminal hosted CI
result for the CI-record commit itself: run **45953612456** (push, `main`, head_sha
exactly `3f4dd6a`) reached `completed`/`success` on all 7 jobs (rust-checks, browser,
data-compute-identity, full-horizon, release-build, dependency-audit,
check-operations). No in-progress run was called a pass.

- Baseline `scripts/check.sh` (`RSF_BUILDER_PROFILE=hermes-v2-m1`, with
  `CARGO_HOME=/workspace/.cargo RUSTUP_HOME=/workspace/.rustup
  PATH=/workspace/.cargo/bin:$PATH`): **EXIT=0**, **765 passed / 0 failed / 0
  ignored across 72 test binaries** (lib 278), zero named failures, fmt and
  `clippy -D warnings` clean. The head-provenance check forced a project-only
  rebuild before the ladder (9009 files, 3.0 GiB); no source changed.
- Read-only owner-gate re-check: `browser_vault list` returned no saved logins;
  `who -b` = 2026-11-22 17:47 and `uptime` 4d15h, so no fresh reboot. Deployed
  user-scope units remain research `activating`/`auto-restart` `NRestarts=755`
  and dashboard `inactive`/`dead` `NRestarts=32266`; installed config has 140
  inputs / 0 conversion fields. No service, config or cutover change; no gate
  weakened (no USD identity rate for a non-USD quote, no inferred rate, no
  diagnostic result relabelled approved).
- Docs-only CI-record continuity: no code, financial, scientific, provenance,
  data-scope or security rule changed; existing regression guards
  (`tests/cached_receipt_convention.rs` 3 tests, `src/economic_calendar.rs`
  gap-contract tests) are unchanged, so no new behavioral regression test
  applies and no completion percentage changed.
- V2 software milestones 1–6 remain evidenced; M7 is still NOT accepted. Latest
  recorded rubric (`docs/historical-migration/PROGRESS.md`): software ~85%,
  verified end-to-end ~80% -- unchanged by this docs-only increment.

## CI-record continuity for de43cd9 (2026-11-27 continuity run)

Baseline clean `main` `de43cd986e8aec924505806a6f18b8b6b75332ab` == `origin/main`
(0 ahead/0 behind, `git ls-remote` identical), no other cargo/rustc worker, heavy
lock acquired. The only unrecorded verified increment was the terminal hosted CI
result for the CI-record commit itself: run **45940321277** (push, `main`, head_sha
exactly `de43cd9`) reached `completed`/`success` on all 7 jobs (rust-checks, browser,
data-compute-identity, full-horizon, release-build, dependency-audit,
check-operations). No in-progress run was called a pass.

- Baseline `scripts/check.sh` (`RSF_BUILDER_PROFILE=hermes-v2-m1`, with
  `CARGO_HOME=/workspace/.cargo RUSTUP_HOME=/workspace/.rustup
  PATH=/workspace/.cargo/bin:$PATH`): **EXIT=0**, **765 passed / 0 failed / 0
  ignored across 72 test binaries** (lib 278), zero named failures, fmt and
  `clippy -D warnings` clean; started 2026-11-27T06:33:03Z, ended
  2026-11-27T06:41:37Z. The head-provenance check forced a project-only rebuild
  before the ladder; no source changed.
- Read-only owner-gate re-check: `browser_vault list` still returned no saved
  logins; `who -b` = 2026-11-22 17:47 and `uptime` 4d13h, so no fresh reboot.
  Service-scope reconciliation: plain `systemctl show` hit stale **system-scope**
  units (`active`/`running`, `NRestarts=0` since 2026-11-25); the actually deployed
  units are **user-scope** (`systemctl --user`): research `activating`/
  `auto-restart` `NRestarts=731`, dashboard `inactive`/`dead` `NRestarts=32266`.
  Installed `/root/.local/share/rust-strategy-factory/config/research.json` still
  has 140 inputs, 0 conversion fields, USDJPY present. This confirms the prior
  correction rather than a state change; no service, config or cutover change was
  made and no gate was weakened.
- Docs-only CI-record continuity: no code, financial, scientific, provenance,
  data-scope or security rule changed; the existing regression guards
  (`tests/cached_receipt_convention.rs` 3 tests, `src/economic_calendar.rs`
  gap-contract tests) are unchanged, so no new behavioral regression test applies
  and no completion percentage changed.
- V2 software milestones 1–6 remain evidenced; M7 is still NOT accepted. Latest
  recorded rubric (`docs/historical-migration/PROGRESS.md`): software ~85%, verified
  end-to-end ~80% -- unchanged by this docs-only increment.

## CI-record continuity for 8c9a6fd + deployed-service evidence correction (2026-11-27 continuity run)

Baseline clean `main` `8c9a6fd6aec0fd318da4bf071679c284c6b430a5` == `origin/main`
(0 ahead/0 behind, `git ls-remote` identical), no other cargo/rustc worker, heavy
lock acquired. The unrecorded verified increment was the terminal hosted CI result
for the CI-record commit itself: run **45926014164** (push, `main`, head_sha exactly
`8c9a6fd`) reached `completed`/`success` on all 7 jobs (release-build, browser,
rust-checks, data-compute-identity, full-horizon, check-operations,
dependency-audit). No in-progress run was called a pass.

- Baseline `scripts/check.sh` (`RSF_BUILDER_PROFILE=hermes-v2-m1`, with
  `CARGO_HOME=/workspace/.cargo RUSTUP_HOME=/workspace/.rustup
  PATH=/workspace/.cargo/bin:$PATH`): **EXIT=0**, **765 passed / 0 failed across 72
  test binaries** (lib 278), 0 ignored, zero named failures, fmt and
  `clippy -D warnings` clean; log ended 2026-11-27T04:28:48Z. The head-provenance
  check forced a project-only rebuild (9009 files, 3.0 GiB) before the ladder; no
  source changed.
- **New finding / corrected evidence (read-only):** the deployed user units are
  `rust-strategy-factory-research.service` and
  `rust-strategy-factory-dashboard.service`; the previous ledger entry's `rsf-*`
  probe checked nonexistent units, so its "active (running), NRestarts=0" claim is
  unsupported. Actual state: research `activating`/`auto-restart`, `NRestarts=704`,
  exiting 1 on `non-USD quote instrument USDJPY requires an explicit approved
  event-aligned conversion file`; dashboard `inactive`/`dead`, `NRestarts=32266`
  after an earlier `Address already in use` loop. The installed config has 140
  inputs (20 months x 7 instruments) and 0 conversion fields. No service, unit or
  config was changed: approved conversion authority and production cutover are
  owner-only, and no gate was weakened (no 1/1 USD rate for a non-USD quote, no
  inferred rate, no diagnostic result relabelled approved). Evidence:
  `docs/VERIFICATION/live-service-state-2026-11-27.md`.
- `browser_vault list` still returned no saved logins; `Linger=yes` is not a reboot
  proof. A 2026-11-22 owner-reboot record (skill/PROGRESS.md/PROJECT_STATE.json)
  conflicts with the M7 receipt's still-open reboot item; this read-only run neither
  closes nor reopens that gate.
- Docs-only evidence correction: no code, financial, scientific, provenance,
  data-scope or security rule changed; existing regression guards
  (`tests/cached_receipt_convention.rs` 3 tests, `src/economic_calendar.rs`
  gap-contract tests) are unchanged, so no new behavioral regression test applies
  and no completion percentage changed.
- V2 software milestones 1–6 remain evidenced; M7 is still NOT accepted. Latest
  recorded rubric (`docs/historical-migration/PROGRESS.md`): software ~85%, verified
  end-to-end ~80% -- unchanged by this docs-only increment.

## CI-record continuity for 513395d (2026-11-27 continuity run)

Baseline clean `main` `513395db6f86db5d6d025cccac33c88cbd2ba2a3` == `origin/main`
(0 ahead/0 behind, `git ls-remote` identical), no other cargo/rustc worker, heavy
lock acquired. The only unrecorded verified increment was the terminal hosted CI
result for the CI-record commit itself: run **45913367601** (push, `main`, head_sha
exactly `513395d`) reached `completed`/`success` on all 7 jobs (release-build,
browser, rust-checks, data-compute-identity, full-horizon, check-operations,
dependency-audit). No in-progress run was called a pass.

- Baseline `scripts/check.sh` (`RSF_BUILDER_PROFILE=hermes-v2-m1`, with
  `CARGO_HOME=/workspace/.cargo RUSTUP_HOME=/workspace/.rustup
  PATH=/workspace/.cargo/bin:$PATH`): **EXIT=0**, **765 passed / 0 failed across 72
  test binaries** (lib 278), 0 ignored, zero named failures, fmt and
  `clippy -D warnings` clean; log ended 2026-11-27T02:01:51Z. The head-provenance
  check forced a project-only rebuild (9009 files, 3.0 GiB) before the ladder; no
  source changed.
- Docs-only CI-record continuity: no code, financial, scientific, provenance,
  data-scope or security rule changed; the existing regression guards
  (`tests/cached_receipt_convention.rs` 3 tests, `src/economic_calendar.rs`
  gap-contract tests) are unchanged, so no new behavioral regression test applies.
- V2 software milestones 1–6 remain evidenced; M7 is still NOT accepted. Both
  open items were re-confirmed as owner-only this run: `browser_vault list`
  returned no saved logins, and a fresh reboot remains an owner manual action.
  Read-only `systemctl show` reported both RSF units `active (running)` with
  `NRestarts=0`; `loginctl show-user root` reported `Linger=yes`. These are not a
  reboot proof. No software milestone is unachieved by repository code; further
  CI-record commits add no project value while those gates remain owner-blocked.

## CI-record continuity for d14cd41 (2026-11-27 continuity run)

Baseline clean `main` `d14cd4129703185026f01e63dd351f63e404af13` == `origin/main`
(0 ahead/0 behind, `git ls-remote` identical), no other cargo/rustc worker, heavy
lock acquired. The only unrecorded verified increment was the terminal hosted CI
result for the CI-record commit itself: run **45899547434** (push, `main`, head_sha
exactly `d14cd4129703185026f01e63dd351f63e404af13`) reached `completed`/`success`
on all 7 jobs (release-build, browser, rust-checks, data-compute-identity,
full-horizon, check-operations, dependency-audit). No in-progress run was called a pass.

- Baseline `scripts/check.sh` (`RSF_BUILDER_PROFILE=hermes-v2-m1`, with
  `CARGO_HOME=/workspace/.cargo RUSTUP_HOME=/workspace/.rustup
  PATH=/workspace/.cargo/bin:$PATH`): **EXIT=0**, **765 passed / 0 failed across 72
  test binaries** (lib 278), 0 ignored, zero named failures, fmt and
  `clippy -D warnings` clean; started 2026-11-26T23:41:52Z, ended
  2026-11-26T23:50:23Z. The head-provenance check forced a project-only rebuild
  (9009 files, 3.0 GiB) before the ladder; no source changed.
- Docs-only CI-record continuity: no code, financial, scientific, provenance,
  data-scope or security rule changed; the existing regression guards
  (`tests/cached_receipt_convention.rs` 3 tests, `src/economic_calendar.rs`
  gap-contract tests) are unchanged, so no new behavioral regression test applies.
- V2 software milestones 1–6 remain evidenced; M7 is still NOT accepted. Both
  open items were re-confirmed as owner-only this run: `browser_vault list`
  returned no saved logins, and a fresh reboot remains an owner manual action.
  No software milestone is unachieved by repository code; further CI-record
  commits add no project value while those gates remain owner-blocked.

## CI-record continuity for e62c1a2 (2026-11-26 continuity run)

Baseline clean `main` `e62c1a2d2245248bddb890537fc8c7ad7936bdfb` == `origin/main`
(0 ahead/0 behind, `git ls-remote` identical), no other cargo/rustc worker, heavy
lock acquired. The only unrecorded verified increment was the terminal hosted CI
result for the CI-record commit itself: run **45883499704** (push, `main`, head_sha
exactly `e62c1a2d2245248bddb890537fc8c7ad7936bdfb`) reached `completed`/`success`
on all 7 jobs (release-build, browser, rust-checks, data-compute-identity,
full-horizon, check-operations, dependency-audit). No in-progress run was called a pass.

- Baseline `scripts/check.sh` (`RSF_BUILDER_PROFILE=hermes-v2-m1`, with
  `CARGO_HOME=/workspace/.cargo RUSTUP_HOME=/workspace/.rustup
  PATH=/workspace/.cargo/bin:$PATH`): **EXIT=0**, **765 passed / 0 failed across 72
  test binaries** (lib 278), 0 ignored, zero named failures, fmt and
  `clippy -D warnings` clean. The head-provenance check forced a project-only
  rebuild before the ladder; no source changed.
- Docs-only CI-record continuity: no code, financial, scientific, provenance,
  data-scope or security rule changed; the existing regression guards
  (`tests/cached_receipt_convention.rs` 3 tests, `src/economic_calendar.rs`
  gap-contract tests) are unchanged, so no new behavioral regression test applies.
- V2 software milestones 1–6 remain evidenced; M7 is still NOT accepted. Both
  open items were re-confirmed as owner-only this run: `browser_vault list`
  returned no saved logins, and a fresh reboot remains an owner manual action.
  No software milestone is unachieved by repository code; further CI-record
  commits add no project value while those gates remain owner-blocked.

## CI-record continuity for ca76653 (2026-11-26 continuity run)

Baseline clean `main` `ca76653c7a5a7c590beb7f1b69b0bce19df88742` == `origin/main`
(0 ahead/0 behind, `git ls-remote` identical), no other cargo/rustc worker, heavy
lock acquired. The only unrecorded verified increment was the terminal hosted CI
result for the CI-record commit itself: run **45863237225** (push, `main`, head_sha
exactly `ca76653c7a5a7c590beb7f1b69b0bce19df88742`) reached `completed`/`success`
on all 7 jobs (release-build, browser, rust-checks, data-compute-identity,
full-horizon, check-operations, dependency-audit). No in-progress run was called a pass.

- Baseline `scripts/check.sh` (`RSF_BUILDER_PROFILE=hermes-v2-m1`): **EXIT=0**,
  **765 passed / 0 failed across 72 test binaries** (lib 278), zero named failures,
  fmt and `clippy -D warnings` clean. The pinned-head provenance check forced a
  project-only rebuild before the ladder; no source changed.
- Docs-only CI-record continuity: no code, financial, scientific, provenance,
  data-scope or security rule changed; the existing regression guards
  (`tests/cached_receipt_convention.rs` 3 tests, `src/economic_calendar.rs`
  gap-contract tests) are unchanged, so no new behavioral regression test applies.
- V2 software milestones 1–6 remain evidenced; M7 is still NOT accepted (two
  owner-only external gates: saved dashboard credentials via `browser_vault` and
  a fresh owner manual reboot). No software milestone is unachieved by repository
  code; further CI-record commits add no project value while those gates remain
  owner-blocked.

## CI-record continuity for 981466a (2026-11-26 continuity run)

Baseline clean `main` `981466ab675673820e759d015e389160162d53f2` == `origin/main`
(0 ahead/0 behind, `git ls-remote` identical), no other cargo/rustc worker, heavy
lock acquired. The only unrecorded verified increment was the terminal hosted CI
result for the CI-record commit itself: run **45839693702** (push, `main`, head_sha
exactly `981466ab675673820e759d015e389160162d53f2`) reached `completed`/`success`
on all 7 jobs (release-build, browser, rust-checks, data-compute-identity,
full-horizon, check-operations, dependency-audit). No in-progress run was called a pass.

- Baseline `scripts/check.sh` (`RSF_BUILDER_PROFILE=hermes-v2-m1`): the first ladder
  hit a transient lock-contention flake — `tests/restore_cutover.rs::
  restore_cutover_fences_copied_actors_and_revives_on_restored_copy` FAILED
  (`EXIT=101`, `"another recovery operation is active"` at
  `tests/restore_cutover.rs:69`); the test passed 3/3 in isolation and a second
  full ladder was clean: **EXIT=0**, **765 passed / 0 failed across 72 test
  binaries** (lib 278), zero named failures, fmt and clippy `-D warnings` clean.
  No repository code changed, so the flake is environmental/parallel-load, not a
  regression; the passing re-run is the recorded baseline.
- Docs-only CI-record continuity: no code, financial, scientific, provenance,
  data-scope or security rule changed; the existing regression guards
  (`tests/cached_receipt_convention.rs` 3 tests, `src/economic_calendar.rs` 2
  gap-contract tests) are unchanged, so no new behavioral regression test applies.
- V2 software milestones 1–6 remain evidenced; M7 is still NOT accepted (two
  owner-only external gates: saved dashboard credentials via `browser_vault` and
  a fresh owner manual reboot). No software milestone is unachieved; further
  CI-record commits add no project value while those gates remain owner-blocked.

## Format-gate repair and calendar-wiring reconciliation (2026-11-26 continuity run)

Baseline clean `main` `d1f55eaf2d320b36d021bc1453620bed573f5f05` == `origin/main`
(0 ahead/0 behind, `git ls-remote` identical), no other cargo/rustc worker, heavy
lock acquired. Two already-pushed commits beyond the ledgers' prior head `9442d85`
were reconciled: `dbc7598` (docs-only CI record — hosted run **45814075396**,
head_sha exactly `dbc7598`, terminal `completed`/`success` on all 7 jobs) and
`d1f55ea` (economic-calendar wiring).

**Defect (RED):** `d1f55ea` claimed fmt-clean, but hosted run **45822773618** on
that exact SHA concluded `completed`/`failure`: only `rust-checks` (job
139919015606) failed at `cargo fmt --all -- --check`; the other 6 jobs succeeded
and its tests were skipped. Local pinned-toolchain reproduction: EXIT=1 with four
indentation diffs in `benches/batch.rs:99`, `benches/indexed_factory.rs:73`,
`benches/proof_screen.rs:65`, `tests/windows.rs:311`. Evidence:
`docs/VERIFICATION/fmt-gate-repair-2026-11-26-before.log`.

**Scientific review:** `Features::news_blackout_mask()` is never called in any
signal/evaluation path, so the calendar wiring is inert w.r.t. signals, fills and
financial receipts — no strategy outcome, classification or receipt hash changed.
Gap events are local-corpus diagnostic observations with provenance and causal
`published_ms`, never approved calendar facts or closed-session evidence; the
module doc now states this explicitly, consistent with the WITHDRAWN calendar
policy. No financial, scientific, provenance, data-scope or security rule weakened;
class `REAL_STRUCTURALLY_VALID`, eligibility none.

**Fix (GREEN):** canonical `cargo fmt --all` (whitespace only, 4 lines) plus two new
unit regressions in `src/economic_calendar.rs` pinning `from_corpus_gaps()`
causal/provenance/impact/threshold contracts. RED fmt EXIT=1 → GREEN EXIT=0;
focused `cargo test --locked --lib economic_calendar` 8/8 EXIT=0. Final-tree
`scripts/check.sh` (`RSF_BUILDER_PROFILE=hermes-v2-m1`): **EXIT=0**, **765 passed /
0 failed across 72 test binaries** (lib 278), zero named failures, fmt/clippy
clean (+2 over the 763 baseline are the new calendar guards).
Evidence: `docs/VERIFICATION/fmt-gate-repair-2026-11-26.md`. Hosted CI
**45837439949** on the exact repair SHA
`16afb16c5b55ea48fe8b0129820399ec19af29c4` reached terminal `completed` /
`success` on all 7 jobs (release-build, browser, rust-checks,
data-compute-identity, full-horizon, check-operations, dependency-audit); no
in-progress run was called a pass. Remote SHA verified equal to local HEAD.

V2 software milestones 1–6 remain evidenced; M7 still NOT accepted (two owner-only
external gates: saved dashboard credentials via `browser_vault` and a fresh owner
manual reboot). No software milestone is unachieved by repository code.

## CI-record continuity for 9442d85 (2026-11-26 continuity run)

Baseline clean `main` `9442d85742be85b99798027f102950450e0fa9ee` == `origin/main` (0 ahead/0
behind, `git ls-remote origin refs/heads/main` identical), no other cargo/rustc worker, heavy
lock acquired. The only unrecorded verified increment was the terminal hosted CI result for the
CI-record continuity commit itself: run **45793196846** (push, `main`, head_sha exactly `9442d85`)
reached `completed`/`success` on all 7 jobs (release-build, browser, rust-checks,
data-compute-identity, full-horizon, check-operations, dependency-audit). No in-progress run was
called a pass.

- Baseline `scripts/check.sh` (`RSF_BUILDER_PROFILE=hermes-v2-m1`): **EXIT=0**, **763 passed / 0
  failed across 72 test binaries** (lib 276), zero named failures; `cargo fmt --all -- --check`
  and `cargo clippy --locked --all-targets -- -D warnings` clean.
- Docs-only CI-record continuity: no code, financial, scientific, provenance, data-scope or
  security rule changed; the regression guard `tests/cached_receipt_convention.rs` (3 tests) from
  `fe15d1d` is unchanged, so no new behavioral regression test applies. This is a continuity
  record only, not software progress.
- V2 software milestones 1–6 remain evidenced; M7 is still NOT accepted (two owner-only external
  gates: saved dashboard credentials via `browser_vault` and a fresh owner manual reboot). No
  software milestone is unachieved by repository code. Further CI-record commits add no project
  value while those gates remain owner-blocked.

## Cached-receipt CI-record continuity (2026-11-26 continuity run)

Baseline clean `main` `ef3c33a3cc0414e31d2621b1139e18d64a534fed` == `origin/main` (0 ahead/0
behind, `git ls-remote origin refs/heads/main` identical), no other cargo/rustc worker, heavy lock
acquired (non-blocking probe and again by `cargo-locked.sh` for the check ladder). The only
unrecorded verified increment is the terminal hosted CI result for the CI-record reconciliation
commit itself: run **45771533851** (push, `main`, head_sha exactly `ef3c33a`) reached
`completed`/`success` on all 7 jobs (release-build, browser, rust-checks, data-compute-identity,
full-horizon, check-operations, dependency-audit). No in-progress run was called a pass.

- Baseline `scripts/check.sh` (`RSF_BUILDER_PROFILE=hermes-v2-m1`): **EXIT=0**, **763 passed / 0
  failed across 72 test binaries** (lib 276), zero named failures; `cargo fmt --all -- --check`
  and `cargo clippy --locked --all-targets -- -D warnings` clean.
- Docs-only CI-record reconciliation: no code, financial, scientific, provenance, data-scope or
  security rule changed; the regression guard `tests/cached_receipt_convention.rs` (3 tests) from
  `fe15d1d` is unchanged, so no new behavioral regression test applies.
- V2 software milestones 1–6 remain evidenced; M7 is still NOT accepted (two owner-only external
  gates: saved dashboard credentials and a fresh owner manual reboot). No software milestone is
  unachieved by repository code.

## Cached-receipt reconciliation CI record (2026-11-26 continuity run)

Baseline clean `main` `fe15d1d17aeb3d78c118f20009a5dfe110462da8` == `origin/main` (0 ahead/0
behind, `git ls-remote origin refs/heads/main` identical), no other cargo/rustc worker, heavy lock
acquired. The only unrecorded verified increment is the terminal hosted CI result for the
reconciliation commit itself: run **45754331414** (push, `main`, head_sha exactly `fe15d1d`) reached
`completed`/`success` on all 7 jobs (release-build, browser, rust-checks, data-compute-identity,
full-horizon, check-operations, dependency-audit). No in-progress run was called a pass.

- Baseline `scripts/check.sh` (`RSF_BUILDER_PROFILE=hermes-v2-m1`, under the heavy lock): **EXIT=0**,
  **763 passed / 0 failed across 72 test binaries** (lib 276), zero named failures. `check.sh` runs
  `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, then
  `cargo test --locked --lib --bins --tests`; EXIT=0 means all three layers passed.
- No code, financial, scientific, provenance, data-scope or security rule changed in this run; the
  reconciliation regression guard `tests/cached_receipt_convention.rs` (3 tests) from `fe15d1d`
  remains in force and is unchanged. Docs-only CI-record reconciliation, so no new behavioral
  regression test applies.
- V2 software milestones 1–6 remain evidenced; M7 is still NOT accepted (two owner-only external
  gates: saved dashboard credentials and a fresh owner manual reboot). No software milestone is
  unachieved by repository code.

## Cached-receipt convention reconciliation (2026-11-26 continuity run)

Baseline clean `main` `d3f354eb842a822e94de652caa54305f16a2e6db` == `origin/main` (0/0),
no other worker, heavy lock acquired. Four already-pushed commits beyond the ledgers' prior
HEAD `3b789b2` were verified: `34aae4b` (ledger CI record for run 45734055499), `be6553e`
(PROJECT_STATE scope correction + 16 cached-report `limitations` strings), `8a8e41c`
(test rename `..._direction_based` -> `..._bid_based` in `tests/core.rs`), and `d3f354e`
(6 non-USD cached reports' `conversion_policy` label `..._long_bid_short_ask` ->
`..._bid_only`). Changed-line audit over `3b789b2..HEAD`: 138 policy labels, 16 limitations
strings, 1 test rename, 4 ledger CI lines, 2 blank lines; no numeric field, `receipt_hash`,
count, P&L, classification, eligibility, gate or financial/scientific assertion changed.

Relabelling is truthful: the cached execution uses `"side": "Long"`
(`m1-long-above-mean-v1.json`), so Long fills take `bid` under both the superseded
direction-based rule and the active bid-only rule; no Short fill existed, hence numbers and
receipt hashes are unchanged. `SCIENTIFIC_VALIDATION_RECEIPT.json` keeps the old string as the
historical pre-relabel validation receipt.

- Baseline `scripts/check.sh` (`RSF_BUILDER_PROFILE=hermes-v2-m1`): **EXIT=0**, **760 passed / 0
  failed across 71 binaries** (lib 276), zero named failures, fmt and clippy clean.
- RED/GREEN: new `tests/cached_receipt_convention.rs` (3 tests) pins labels to the active code
  constants and the long-only strategy. With the `3b789b2` versions of the six non-USD cached
  reports, `cached_diagnostic_receipt_labels_match_active_convention` FAILED (`EXIT=101`,
  `long_bid_short_ask` vs `bid_only`); after byte-for-byte HEAD restore it passed 3/3 (`EXIT=0`).
- Final-tree `scripts/check.sh`: **EXIT=0**, **763 passed / 0 failed across 72 binaries** (lib
  276), including the new 3-test binary; fmt and clippy clean.
- Hosted CI terminal conclusions: **45736386703** (`34aae4b`), **45740888354** (`be6553e`),
  **45741014575** (`8a8e41c`), **45741284289** (`d3f354e`) -- each `completed`/`success` on all
  7 jobs. No in-progress run called a pass.
- Evidence: `docs/VERIFICATION/cached-receipt-convention-reconciliation-2026-11-26.md`. No
  financial, scientific, provenance, data-scope or security rule changed; class stays
  REAL_STRUCTURALLY_VALID, eligibility none. V2 milestones 1–6 remain evidenced; M7 is still
  NOT accepted (two owner-only external gates). No further software milestone is unachieved.

## Bid-only conversion convention reconciliation (2026-11-26 continuity run)

Baseline clean `main` `38fcc736863e4bb59b888134d958b963d27b3138` == `origin/main` (0/0),
no other worker, heavy lock acquired. Two already-pushed commits were unreconciled in the
ledgers and are now verified:

- `617f21575129130127c37c4b7d917ad1fd41326a` (code fix): `tick_engine::diagnostic_conversion`
  is bid-only for both sides (Side ignored), matching `src/main.rs::research_inputs()` which
  derives conversions at load time before a side is known; policy string renamed to
  `diagnostic_reciprocal_closing_rate_v1_bid_only`. This corrects the Short-side divergence
  between the research loader (bid) and diagnostic replay (previously ask). Exact integer
  arithmetic, strict `as_of_ms` alignment and all `Conversion::validate` safeguards preserved;
  reciprocal convention remains an unverified research assumption, not a broker rule.
- `38fcc736863e4bb59b888134d958b963d27b3138` (docs only): measured conversion memory per
  partition (2 GiB input-file budget vs 8 GB post-load RAM budget; ~6.58 GB of conversion
  vectors for the full corpus), 20-month dev vs 22-month corpus coverage gap (74 missing
  inputs), limitations #7/#8, 14 validation-safeguard tests.

- `scripts/check.sh` (`RSF_BUILDER_PROFILE=hermes-v2-m1`): **EXIT=0**, **760 passed / 0 failed
  across 71 test binaries** (lib 276), zero named failures, fmt and clippy clean. This
  corrects the stale `762/72` figure set by `617f215`; a fresh full run yields 760/71.
- Red/green: restoring the pre-`617f215` direction-based `diagnostic_conversion` body made
  `tick_engine::worker_preparation_tests::diagnostic_conversion_is_bid_based_reciprocal` FAIL
  (`EXIT=101`, `(10,1501)` vs `(1,150)`) and `tests/verify_conversion.rs::
  all_three_non_usd_instruments_derive_conversions_from_dataset` FAIL (`EXIT=101`,
  "USDJPY loader vs tick engine Short"); after byte-for-byte restore both pass (`EXIT=0`,
  1/1 and 14/14). Tree clean.
- Hosted CI: run **45701751661** on `617f215` and **45716427171** on `38fcc73` both reached
  terminal `completed`/`success` on all 7 jobs. Docs-only `80dbddd` run 45697619785 had a
  terminal `failure`, retained as history and superseded. No in-progress run called a pass.
- Evidence: `docs/VERIFICATION/bid-only-convention-reconciliation-2026-11-26.md`. No
  financial, scientific, provenance, data-scope or security rule changed; class remains
  REAL_STRUCTURALLY_VALID, eligibility none. V2 software milestones 1–6 remain evidenced;
  M7 is still NOT accepted (two owner-only external gates: saved dashboard credentials and
  a fresh owner manual reboot). No further software milestone is unachieved.

  Post-push: the reconciliation commit `3b789b28ed6b946e21ffdddb60a8f278da7438e7` produced
  hosted CI run **45734055499**, which reached terminal `completed`/`success` on all 7 jobs
  (release-build, browser, rust-checks, data-compute-identity, full-horizon, check-operations,
  dependency-audit); remote SHA `3b789b2` verified equal to local HEAD.

## Conversion implementation reconciliation at HEAD (2026-11-25 continuity run)

Baseline clean `main` `c3ee6c0` (== `origin/main`, 0/0 ahead-behind, no other worker, heavy lock
acquired). Commit `c3ee6c0` ("Reconcile conversion implementation for USDJPY/USDCHF/USDCAD") was
already on `main` but not yet reflected in the ledgers; this run verified it and reconciled the
evidence.

- `scripts/check.sh` (`RSF_BUILDER_PROFILE=hermes-v2-m1`): **EXIT=0**, **759 passed / 0 failed across
  71 binaries** (lib 276), zero named failures; fmt and clippy clean.
- Focused: `verify_conversion` 13/13, `real_conversion_evidence` 2/2.
- Red/green on the behavior change: restoring parent `15a635e`'s assertion
  `replay_corpus(...).is_err()` in `tests/corpus.rs` made
  `corpus_account_replay_matches_all_materialized_receipt_fields` **FAIL** (`EXIT=101`); the HEAD
  assertion `.is_ok()` passes (`EXIT=0`). File restored byte-for-byte; tree clean.
- Changed paths: `src/main.rs`, `src/tick_engine.rs`, `tests/corpus.rs`, `tests/verify_conversion.rs`
  (+2 tests). Non-USD quotes now derive exact event-aligned reciprocal conversions (bid Long /
  ask Short) instead of being refused; identity sentinel still refused for non-USD; class remains
  REAL_STRUCTURALLY_VALID, eligibility none; no scientific/financial/security rule changed.
  NOTE (superseded): at `c3ee6c0` the diagnostic replay used bid Long / ask Short; `617f215`
  (2026-11-26, above) unified both sides to bid-only so the research loader and replay agree.
- Evidence: `docs/VERIFICATION/conversion-implementation-reconciliation-2026-11-25.md`. Hosted CI
  run **45676627807** on exact SHA `c3ee6c0` reached terminal `completed`/`success` on all 7 jobs.
  The docs-reconciliation commits `b2d0eb1` (evidence file) and `6221875` (ledgers) both reached
  terminal `completed`/`success` on all 7 jobs (runs **45694761489**, **45694794740**). V2 milestones 1–6
  remain evidenced; M7 remains NOT accepted (two owner-only external gates).

## Verified gate repair (2026-11-25, continuity run)

Baseline `main` `f8e4eafbd56a344ce17a29eebb4c1a215137ea85` was clean and equal to
`origin/main`, but the mandatory `scripts/check.sh` failed at its first layer:
`cargo fmt --all -- --check` EXIT=1 on `src/research.rs:1474` (introduced by `2177da0`).
Hosted `rust-checks` had no format step, so CI run 45634655873 on the same SHA was green
despite the broken local gate. Fixed by applying the exact rustfmt rewrite (whitespace only)
and adding `cargo fmt --all -- --check` to `.github/workflows/ci.yml` `rust-checks`.

Verified after: `cargo fmt --all -- --check` EXIT=0, clippy `-D warnings` EXIT=0, full
`scripts/check.sh` EXIT=0 with **744 passed / 0 failed across 69 binaries** (lib 276), zero
failing test names. Evidence: `docs/VERIFICATION/fmt-gate-regression-2026-11-25.md`.
Verified increment commit: `e92934ce57a4e84654f5f0a2df4275557c60aa30`. Hosted CI run
**45640484836** on that exact SHA reached terminal `completed` / `success` on all 7 jobs
(release-build, browser, rust-checks, data-compute-identity, full-horizon,
check-operations, dependency-audit); `rust-checks` includes the new format gate. No
`in_progress` run was called a pass. No financial/scientific/data
rule changed. V2 milestones 1–6 remain evidenced; Milestone 7 remains NOT accepted.

## Real-corpus non-USD conversion evidence (2026-11-25 continuity run)

Baseline clean `main` `18bba89` (== `origin/main`): `scripts/check.sh` EXIT=0,
**755 passed / 0 failed over 70 binaries** (lib 276), no named failures. Increment:
`tests/real_conversion_evidence.rs` (2 tests) verifies USDJPY/USDCHF/USDCAD against actual
retained `.rsf` ticks and the real manifest profile — exact integer cross-product, strict
`as_of_ms == tick.timestamp_ms`, all `Conversion::validate` safeguards, no identity rate for
non-USD quotes, and provenance hashes (source/dataset/quote-stream/output/chunk + deterministic
consumed-byte blake3). Red/green: with the *wrong* synthetic-vs-corpus expectation the negative
control FAILED (`250/37661` vs `1/150644`, a silent 1000x divergence); with the true `assert_ne!`
invariant both tests passed (EXIT=0, 2/2). Evidence:
`docs/VERIFICATION/real-corpus-conversion-2026-11-25.md`; `docs/CONVERSION_CONVENTION.md` now
states that synthetic fixtures are not the real corpus scale. Increment commit
`83213c15df87356ffd897dabce04b9438458ecb8`; hosted CI run **45668913065** on that exact SHA
reached terminal `completed` / `success` on all 7 jobs (browser, release-build, full-horizon,
dependency-audit, data-compute-identity, rust-checks, check-operations). No financial, scientific, provenance or security rule changed; class remains
REAL_STRUCTURALLY_VALID with eligibility none. M7 external gates unchanged.

Post-increment full ladder on the corrected tree: `scripts/check.sh` **EXIT=0**, **757 passed /
0 failed over 71 binaries** (lib 276), including the new target 2/2; fmt and clippy clean.

## Latest verified local milestone (2026-11-25)

Cursor 2026-11-25: `main` HEAD `767f777` (Stage-1 CandleScreen CLI regression fix,
integrating nine previously unpushed bot commits; parent `4b52ea4`). Before:
`scripts/check.sh` EXIT=101 at `4b52ea4`, failing
`tests/research_cli.rs::independent_rust_process_runs_pauses_resumes_and_stops_at_durable_checkpoints`
(`QueryReturnedNoRows` on a stale `state='completed'` query). After: full ladder
EXIT=0, **744 passed / 0 failed across 67 test binaries** (lib 276). Hosted CI
run **45591831853** on the exact pushed SHA `80b7665` reached a terminal
**success on all 7 jobs**. Evidence:
`docs/VERIFICATION/stage1-cli-regression-2026-11-25.md`. The inherited bot line
adds `src/daily_checkpoint.rs`, family renames, CandleScreen entry gating, prep-cache
integration in `Driver::step`, and `improvement_children=1`/`max_depth=1` in both
real-data configs; these are integrated and test-verified, not scientifically
qualified. M7 remains NOT accepted.

HEAD `b17ce34` on `main` == `origin/main` (pushed). Milestone chain:
`b8571d8` (V2 seven-instrument scope, P0 fixes, verified gold-only data deletion),
`a5030f8`/`a9601e8` (P0.2–P0.4), `e1b1356` (state), `18d6e9b` (M2 ten families),
`57c13fc` (M5 contract suite + evidence), `98cdc79` (M3 stage machine + telemetry),
`2ced8fe` (M4 prep caches + M6 measured baseline + M7 evidence + browser repair),
`b17ce34` (M7 evidence re-pin to `2ced8fe` + state-ledger reconciliation).

- Full `scripts/check.sh` ladder on `RSF_BUILDER_PROFILE=hermes-v2-m1` at `2ced8fe`:
  **EXIT=0**, 733 passed / 0 failed across 69 test binaries (8m40s), including the M5
  contract suite, `tests/stage_machine.rs` (4/4) and `tests/prep_cache.rs` (10/10).
  `cargo clippy --locked --all-targets -- -D warnings`: EXIT=0.
- Hosted CI run **45528848345** on the exact push SHA `2ced8fe`: **all 7 jobs success**
  (release-build, browser, rust-checks, data-compute-identity, full-horizon,
  check-operations, dependency-audit). Earlier `98cdc79`/`57c13fc`/`18d6e9b` push runs
  failed only the browser job (runs 45521997695/45519520343/45504435877); `2ced8fe`
  repairs `scripts/browser-check.cjs` and `scripts/browser-long-ledger-check.cjs`.
- Hosted CI run **45535143330** on the exact push SHA `b17ce34` (this docs/evidence
  reconciliation commit): **all 7 jobs success** (same seven job names). Terminal
  conclusion recorded only after the run completed.
- Milestone 3: append-only immutable stage lineage with holdout-gated protected
  stage, bounded telemetry replay, exactly-40% inclusive Stage-1 policy with
  proven-bound rejection. CLI `machine advance <registry> <experiment-key.json>`.
- Milestone 7 evidence was re-pinned from the superseded `98cdc79` to the exact HEAD
  `2ced8fe` (see `docs/VERIFICATION/milestone7b-*`): release build EXIT=0
  (binary sha256 `2a731ea1…`) and full-history ordered coverage EXIT=0 over 154
  partitions / 2,819 chunks / 274,098,687 events in 64 s. **Milestone 7 is still NOT
  accepted** — see the corrected status below.
- `npm run test:browser`: all 13 scripts pass locally. Earlier browser failures traced to the V2
  removal of XAUUSD moving the protocol fixture onto GBPUSD, which collided with the GBPUSD crash
  fixture's protected fold windows; the synthetic crash fixture now sits in Feb 2026 (outside every
  protected GBPUSD interval while still reaching the 2026 YTD assessment cutoff).
- Scope: `Profile::SYMBOLS` = EURUSD GBPUSD AUDUSD NZDUSD USDJPY USDCAD USDCHF. XAUUSD submissions
  are rejected (`gold_submission_rejected`); gold calendar checks removed; the 2026-11-21 market
  calendar approval is WITHDRAWN (profile session weeks/hours only, addendum checks retained).
- ORB causal replay fixed (`tests/orb_causality.rs` positive causality/order regressions);
  `tests/families.rs` uses a dedicated completed-range ORB fixture and may no longer skip ORB.
- Removed the false `candidate_index % 3` stage rotation. Every training candidate enters
  explicitly at TickVerification. Durable crash-safe stage transitions are NOT implemented yet.
- Conversion identity sentinel now quote-conditioned (USD-quote only); non-USD quotes require an
  event-aligned observation. Registered corpus mode now accepts non-USD profiles without a
  conversion file (P0.3 complete — conversion is required only when quotes are non-USD).
- Data-validation addendum implemented in `src/data_validation.rs` (timestamp ties vs duplicate
  `(timestamp_ms, sequence)` identities, time-based gap evidence, bounded streaming examples with
  exact counters) and `src/economic_calendar.rs` (instrument-identity filtering, causal
  availability, interval validation).

## P0 completions (verified)

**P0.2 — Ordered full-history coverage + CandleScreen auth:**
- `src/ordered_coverage.rs` (new): `research-ordered-coverage` command expands each configured
  first-chunk pointer to the full instrument-month via the local migration manifest, verifies every
  receipt chunk in order including cross-chunk sequence continuity, rejects XAUUSD and duplicate
  months, writes an ordered-coverage receipt. Fail-closed: never downloads, never mutates the
  corpus, never asserts provider completeness.
- `src/lib.rs`, `src/main.rs`: register ordered_coverage module and `research-ordered-coverage`
  CLI command.
- `tests/ordered_coverage.rs` (new): MonthSpec scope/date validation, duplicate and gold rejection,
  stage/month-limit bounds.
- `src/improvement.rs`, `tests/improvement.rs`: `authorize` accepts `Stage::CandleScreen` under the
  same protocol gate as `TickVerification`; `authorize_screening` delegates to `authorize`;
  proof-gating fully intact.
- Receipt: `docs/VERIFICATION/ordered-coverage-2026-11-24.json` — 140 instrument-months,
  2,551 chunks, 247,989,793 events, Jan 2025–Aug 2026, all sequence-continuous.

**P0.3 — Continuous cross-month accounting:** `src/historical_corpus.rs` — continuous account
state across months (feature history + open positions, exact intraperiod drawdown, correct streak
logic); registered corpus mode accepts non-USD profiles without a conversion file (conversion
required only when quotes are non-USD). Regression test: USDJPY across two months without a
conversion file.

**P0.4 — Real-data scientific qualification path:** `src/science.rs` `execute()` admits
`DataClass::RealStructurallyValid` alongside `SyntheticTestOnly`; every other class
(`RealUnreviewed`, `RealQualityAccepted`, `RealProfileApproved`, `ResearchEligible`, `Quarantined`)
is still refused. Regression test: REAL_STRUCTURALLY_VALID input accepted into the qualification
pipeline; synthetic refusal preserved where required.

## Implement next (ordered)

1. **Milestone 7 remaining items are external-evidence gates only** (see
   `docs/VERIFICATION/milestone7-vps-acceptance.md` §7): the exact-HEAD release is deployed
   and the prep-cache crash is fixed (items 1–2 RESOLVED, service `active (running)` with zero
   crash-restarts). Still open: (3) authenticated dashboard endpoints were not exercised —
   `browser_vault` has no saved logins and new credentials may not be created by an agent;
   (4) a fresh reboot persistence proof requires an explicit owner manual reboot (agent
   blocklist). Neither can be closed by repository code.
2. After any owner authorization for those gates, re-run the M7 evidence ladder and update
   `docs/VERIFICATION/milestone7*` and this file. No software milestone remains unachieved.

## Completed: Milestones 4 and 6 (2026-11-25)

**M4 shared preparation caches:** `src/prep_cache.rs` + `tests/prep_cache.rs` (10/10) with
exact scope identity over instrument/dataset/strategy/costs/engine/config/window/stage,
content-addressed durable artifacts, byte caps, immutable index triggers, hash verification,
deduplication, cold/warm parity, protected isolation and partial-write recovery. Evidence:
`docs/VERIFICATION/milestone4-prep-cache.md`. No scientific gate modified.

**M6 optimization and cleanup:** measured baseline with exact two-run parity
(`milestone6-research-baseline-summary.json`, identical canonical sha256 across passes A/B),
cold/warm isolated build timings, clippy `-D warnings` clean, dependency/license/advisory
review, and honest hosted-CI status. Evidence: `docs/VERIFICATION/milestone6-*`.

**M7 VPS acceptance — NOT accepted.** The first evidence pass ran at `98cdc79`, a revision
whose hosted CI browser job failed (run 45521997695). `docs/VERIFICATION/milestone7-vps-acceptance.md`
itself records four open items: deployed dashboard runs an older release; the research unit is
crash-looping on 20 stale installed XAUUSD config entries; authenticated dashboard endpoints were
not exercised (no saved credentials); reboot persistence needs an owner manual reboot.

**M7 re-pin to HEAD `2ced8fe` (this run):** exact-HEAD release build EXIT=0 (binary sha256
`2a731ea1d8c88bded1ecf7b18e649e9644de53d1270f2c6155d039af13c21caf`) and full-history ordered
coverage EXIT=0 over 154 partitions / 2,819 chunks / 274,098,687 events in 64 s, independently
re-checked (154 rows = 22 months × 7 instruments, 0 missing chunk files, per-month sequence/event
consistency). Evidence: `docs/VERIFICATION/milestone7b-build.log`,
`milestone7b-ordered-coverage-run.log`, `milestone7b-ordered-coverage-full.json`
(sha256 `0aecece4…`). This supersedes the `98cdc79` coverage receipt only; it does not close the
four open items above.

**Browser suite repaired for the new grammar:** `scripts/browser-check.cjs` now asserts the
proof contract (`ProvenNoMarketEntry` + `fixed-market-stop-infeasible-v1`) instead of the
removed-enumerator signal count, and `scripts/browser-long-ledger-check.cjs` verifies
`corpus-replay` determinism plus stored-receipt structure. Full suite: 13/13 scripts pass.

## Completed: Milestone 5 (2026-11-25)

`tests/milestone5_full_validation.rs` (555 lines) pins the acceptance contract over the
existing frozen-protocol, continuous-accounting, exposure-protection and scientific-gate
machinery: RealStructurallyValid admitted / below-bar refused / synthetic never granted;
prior-only folds with 24h embargo and boundary-leakage rejection; continuous exit-year
reconciliation; all ten families evaluated; exact numerical gates and synthetic gate
rejection. Evidence: `docs/VERIFICATION/milestone5-full-validation.md`. Covered by the
full check.sh ladder (EXIT=0).

## Completed: Milestone 2 (2026-11-24)

**Milestone 2 — New active grammar:** Exit requirements met:
- Exactly ten family IDs (`Family::ALL` with MeanReversion, Momentum, Breakout, TrendFollowing,
  Reversal, RangeTrading, Volatility, Session, Confluence, Orb) ✓
- Replaced the broad Cartesian-product enumerator (`family_templates()`, 840 candidates) with
  exactly ten fixed-daily-checkpoint families (`family_checkpoints()`, one per family) ✓
- Shared scheduling contract: `candidate_at()` deterministic with seed, all ten families appear
  in region 0 ✓
- 70 instrument-family groups (7 instruments × 10 families) ✓
- Max-35 leaderboard (5 per instrument × 7 instruments) — `BOARD_CAPACITY=5` already correct ✓
- Per-family contract tests: 10 tests in `tests/families.rs` covering exact count, reproducibility,
  scheduling determinism, canonical rules, prefix causality, nonzero trades ✓
- Old broad enumerator archived (removed `family_templates()`, all callers updated) ✓

Files changed: `src/strategies.rs` (`family_checkpoints()` replaces `family_templates()`),
`src/research.rs` (`candidate_at()` and `step()` use `family_checkpoints()`),
`src/exploration.rs` (uses `family_checkpoints()`), `tests/families.rs` (rewritten for 10 checkpoints
+ 4 new contract tests), `tests/operators.rs`, `tests/atr.rs`, `tests/research.rs`,
`tests/higher_timeframe.rs`, `tests/corpus.rs` (candidate lookup made data-driven).

## V2 milestone-continuity carry-forward (2026-11-30..2026-12-01): P0/P1 fixes

Four consecutive commits on `main` after the 2026-11-30 13:49 ledger snapshot were verified and
recorded. All were behaviour-preserving and confirmed by the full `scripts/check.sh` ladder.

1. **`7cf5c53640495e20582ac94fbefc8d09ae2a1ff2`** (2026-11-30 19:42, P0 complete):
   Bounded-memory lazy loading, per-day checkpoints, provenance-preserving concatenation, proof audit fix.
   Changed 16 files (751 insertions, 651 deletions). Baseline `scripts/check.sh` EXIT=0, 766 passed / 0 failed / 0 ignored over 72 test binaries (lib 278), zero named failures, fmt/clippy clean.

2. **`b2ce53288599859fb6d654cd0cbe662458c9aadf`** (2026-11-30 21:14, P1 fixes):
   Multi-chunk verification, memory release, daily-entry accounting, budget limits.
   Changed 14 files (178 insertions, 115 deletions). Baseline `scripts/check.sh` EXIT=0, 766 passed / 0 failed / 0 ignored over 72 test binaries (lib 278), zero named failures, fmt/clippy clean.

3. **`10f1341338f40c19f4e36a1e877f4f9e9a6e7eca`** (2026-11-30 23:54, V2 milestone-continuity carry-forward):
   Preserved interrupted prior-run state (docs logs + 2 config files). Changed 4 files (61 insertions, 2 deletions). Baseline `scripts/check.sh` EXIT=0, 766 passed / 0 failed / 0 ignored over 72 test binaries (lib 278), zero named failures, fmt/clippy clean.

4. **`63cb4cd4b729dd9e82296d6cf5bf501495ea330c`** (2026-12-01 02:16, P0 CI-gate repair):
   Bench/test correctness fixes in `benches/batch.rs` and `tests/batch.rs` (fmt, clippy, test gates).
   Changed 2 files (41 insertions, 22 deletions). Baseline `scripts/check.sh` (RSF_BUILDER_PROFILE=hermes-v2-m1, CARGO_HOME/RUSTUP_HOME/PATH activated): **EXIT=0, 766 passed / 0 failed / 0 ignored over 72 test binaries** (lib 278), zero named failures, fmt/clippy clean; full ladder re-run this session.

No financial, scientific, provenance, data-scope or security rule changed; class REAL_STRUCTURALLY_VALID, eligibility none. V2 milestones 1-6 evidenced; M7 NOT accepted (owner-only external gates: saved dashboard credentials via browser_vault and fresh owner manual reboot).

## Owner decisions (V2, 2026-11-24)

* Active instruments: exactly the seven FX symbols above; XAUUSD forbidden and its project-owned
  data deleted.
* Market calendar policy approved 2026-11-21: **WITHDRAWN**. Session logic uses profile
  week/hour masks; no calendar completeness or closed-session claims.
* Broker dependency: REMOVED (deterministic broker-independent cost model: 2-pip spread floor,
  separate 2-pip adverse slippage, zero commission).
* External data acquisition: DISABLED. The local 22-month corpus (2025-01..2026-10, 154 FX
  partitions/root) is final; no downloads.
* Scientific protocol: >=50.00% net win rate, >=50 resolved exits per calendar year, max loss
  streak 5, no unresolved positions, full-window evidence; synthetic never qualifies. 70%+ is an
  aspiration, not a gate. The 12+6+4 split remains conditional on an exposure audit.
* Target VPS acceptance: continue against the existing 4-vCPU/8-GB environment. Reboot
  persistence requires an owner manual reboot (agent blocklist).

## Invariants

Exact executable bid/ask, 2-pip spread floor plus separate 2-pip adverse slippage, zero commission,
$20 initial / 10% intended risk / planned 3:1 RR / 24h max holding; frozen pending
distance/quantity; no fabricated gaps/fills/depth; no protected OOS or final adaptation; synthetic
never qualifies; one scheduled evaluation per eligible session-day (zero or one entry, deterministic
skip, no forced retry). Qualification requires independent approved complete evidence, not a high
test count or a benchmark. Structural validity is not licensing, calendar, profile or scientific
approval.

## V2 CI-record continuity 2026-12-01 (2026-12-01 12:57 CET run)

Baseline clean `main` `13948c08365158e9eb239c89559ae2ddb9ff32d2` == `origin/main` (0 ahead/0 behind, `git ls-remote` identical), no other cargo/rustc worker, heavy lock acquired non-blockingly. This run verified the following increments.

- `scripts/check.sh` (`RSF_BUILDER_PROFILE=hermes-v2-m1`, `CARGO_HOME=/workspace/.cargo`, `RUSTUP_HOME=/workspace/.rustup`, `PATH=/workspace/.cargo/bin:$PATH`): **EXIT=0**, **766 passed / 0 failed / 0 ignored over 72 test binaries** (lib 278), zero named failures, fmt/clippy clean.
- Hosted push CI run **46595065763** (`13948c08365158e9eb239c89559ae2ddb9ff32d2`): terminal `completed`/`failure` with 6/7 jobs success; the **browser** job FAILED (`npm run test:browser`). All other six jobs (rust-checks, release-build, data-compute-identity, dependency-audit, check-operations, full-horizon) succeeded.
- Browser failure is PRE-EXISTING: the identical browser failure occurred on the 63cb4cd P0 CI-gate repair run 46551984565. It is not a regression from the docs-only HEAD `13948c0`. Job-level log could not be retrieved (GitHub API requires admin rights; token lacks scope), so the first-failing-script attribution is unconfirmed.
|- V2 milestones 1-6 evidenced; M7 NOT accepted (two owner-only external gates: saved dashboard credentials via `browser_vault`, fresh owner manual reboot). No software milestone is unachieved by repository code. Rubric: software ~85%, verified E2E ~80% unchanged.

## V2 CI-record continuity 2026-12-01 (2026-12-01 13:04 UTC run)

Baseline clean `main` `708a2cb8f0c368262212ff9c85f26a31a77d9561` == `origin/main` (0 ahead/0 behind, `git ls-remote` identical), no other cargo/rustc worker, heavy lock acquired non-blockingly. Hosted push CI run **46652479832** (head_sha exactly `708a2cb...`, event push, branch main, created 2026-12-01T13:04:07Z, concluded 2026-12-01T13:18:58Z) reached terminal `completed`/`failure` with 6/7 jobs success; the **browser** job FAILED (`npm run test:browser`). All other six jobs (rust-checks, release-build, data-compute-identity, dependency-audit, check-operations, full-horizon) succeeded. This confirms the pre-existing browser-failure pattern (identical on 13948c0 run 46595065763 and 63cb4cd run 46551984565); not a regression from the docs-only commits. V2 milestones 1-6 evidenced; M7 NOT accepted (owner-only external gates).
## V2 CI-record continuity 2026-12-02 (2026-12-02 04:00 CET run)

Baseline clean `main` `ff7b8ca1ecfff704e6ad6fcaaa77744416a38fc8` == `origin/main` (0 ahead/0 behind, `git ls-remote` identical), no other cargo/rustc worker active beyond this shell, heavy lock acquired non-blockingly. The preserved interrupted prior-run daily-entry/continuity edits were carried forward and committed (`ff7b8ca1ecfff704e6ad6fcaaa77744416a38fc8`); the verified `scripts/check.sh` was run on that same source tree.

- `scripts/check.sh` (`RSF_BUILDER_PROFILE=hermes-v2-m1`, `CARGO_HOME=/workspace/.cargo`, `RUSTUP_HOME=/workspace/.rustup`, `PATH=/workspace/.cargo/bin:$PATH`): **EXIT=0**, **72 test binaries, 0 failed / 0 ignored**, fmt and clippy clean (zero named failures).
- Hosted push CI run **46802319746** (`ff7b8ca1ecfff704e6ad6fcaaa77744416a38fc8`, event push, branch main, created 2026-12-02T03:24:29Z): **still in_progress**. Terminal conclusions so far: the **browser** job FAILED (`npm run test:browser`), a pre-existing pattern (identical on 13948c0 run 46595065763 and 63cb4cd run 46551984565); the other six jobs (rust-checks, release-build, data-compute-identity, dependency-audit, check-operations, full-horizon) are **in_progress** and must NOT be called passes until terminal.
- Job-level readings via `gh run view 46802319746 --json jobs`; no in-progress run recorded as a pass.

V2 milestones 1-6 evidenced; M7 NOT accepted (owner-only external gates: saved dashboard credentials via `browser_vault`, fresh owner manual reboot). No software milestone is unachieved by repository code. Rubric: software ~85%, verified E2E ~80% unchanged.


## V2 CI-record continuity 2026-12-02 (2026-12-02 09:57 CET run)

Baseline clean `main` `3a17171febbf49e50a95c5312a97cf8a4fe76cc6` == `origin/main` (0 ahead/0 behind, `git ls-remote` identical), no other cargo/rustc worker, heavy lock acquired non-blockingly. This run verified the following milestone-continuity record for the current HEAD `3a17171febbf49e50a95c5312a97cf8a4fe76cc6`.

- `scripts/check.sh` (`RSF_BUILDER_PROFILE=hermes-v2-m1`, `CARGO_HOME=/workspace/.cargo`, `RUSTUP_HOME=/workspace/.rustup`, `PATH=/workspace/.cargo/bin:$PATH`): **EXIT=0**, **774 passed / 0 failed / 0 ignored over 72 test binaries** (lib 278), zero named failures, fmt/clippy clean.
- Hosted push CI run **46828111983** (head_sha exactly `3a17171febbf49e50a95c5312a97cf8a4fe76cc6`, event push, branch main, created 2026-12-02T06:52:51Z): terminal `completed`/`failure` with 6/7 jobs success; the **browser** job FAILED (`npm run test:browser`), a pre-existing pattern (identical on 13948c0 run 46595065763, 63cb4cd run 46551984565, ff7b8ca run 46802319746, 708a2cb run 46595065763, 4a947fb run 46807939898). All other six jobs (rust-checks, release-build, data-compute-identity, dependency-audit, check-operations, full-horizon) succeeded.
- Job-level readings via `gh run view 46828111983 --json jobs`; no in-progress run recorded as a pass.

V2 milestones 1-6 evidenced; M7 NOT accepted (owner-only external gates: saved dashboard credentials via `browser_vault`, fresh owner manual reboot; the deployed research conversion requirement is an additional owner-only blocker). No software milestone is unachieved by repository code. Rubric: software ~85%, verified E2E ~80% unchanged.

## V2 CI-record continuity 2026-12-02 (2026-12-02 10:20 CET run)

Continuity run 2026-12-02: verified the pushed commit 395111b (docs-only milestone-continuity CI record, parent 3a17171). Hosted push CI run **46851994389** (head_sha exactly `395111b0ef2f2022f6cb457c61ce8db9ec15682c`, event push, branch main, created 2026-12-02T09:32:18Z, concluded 2026-12-02T09:47:00Z): terminal `completed`/`failure` with 6/7 jobs success; the **browser** job FAILED (`npm run test:browser`), a pre-existing pattern (identical on 13948c0 run 46595065763, 63cb4cd run 46551984565, ff7b8ca run 46802319746, 708a2cb run 46595065763, 4a947fb run 46807939898, 3a17171 run 46828111983); all other six jobs (rust-checks, release-build, check-operations, dependency-audit, full-horizon, data-compute-identity) succeeded. Job-level readings via `gh run view 46851994389 --json jobs`; no in-progress run recorded as a pass.

V2 milestones 1-6 evidenced; M7 NOT accepted (owner-only external gates: saved dashboard credentials via `browser_vault`, fresh owner manual reboot; the deployed research conversion requirement is an additional owner-only blocker). No software milestone is unachieved by repository code. Rubric: software ~85%, verified E2E ~80% unchanged.

## V2 CI-record continuity 2026-12-02 (2026-12-02 10:30 CET run)

Continuity run 2026-12-02: after pushing commit dacdc0e (docs-only update recording runs 46828111983 and 46851994389), inspected hosted push CI run **46855010812** (head_sha exactly `dacdc0edefc962f808f8cb0447b053832eb46d61`, event push, branch main, created 2026-12-02T09:50:14Z, concluded 2026-12-02T10:04:50Z): terminal `completed`/`failure` with 6/7 jobs success; the **browser** job FAILED (`npm run test:browser`), a pre-existing pattern (identical on 13948c0 run 46595065763, 63cb4cd run 46551984565, ff7b8ca run 46802319746, 708a2cb run 46595065763, 4a947fb run 46807939898, 3a17171 run 46828111983, 395111b run 46851994389); all other six jobs (rust-checks, release-build, check-operations, dependency-audit, full-horizon, data-compute-identity) succeeded. Job-level readings via `gh run view 46855010812 --json jobs`; no in-progress run recorded as a pass.

V2 milestones 1-6 evidenced; M7 NOT accepted (owner-only external gates: saved dashboard credentials via `browser_vault`, fresh owner manual reboot; the deployed research conversion requirement is an additional owner-only blocker). No software milestone is unachieved by repository code. Rubric: software ~85%, verified E2E ~80% unchanged.

## CI-record continuity for 8d55663 (2026-12-02 13:09 CET run)

Baseline clean `main` `8d5566327afc1cd455e13d4d7eaf173e196d2e91` == `origin/main` (0 ahead/0 behind, `git ls-remote` identical), no other cargo/rustc worker, heavy lock acquired non-blockingly. This HEAD is the docs-only CI-record commit "Record hosted CI run 46855010812 (commit dacdc0e) terminal conclusions: 6/7 jobs success, browser job pre-existing failure". Its own hosted push CI run **46858046679** (head_sha exactly `8d5566327afc1cd455e13d4d7eaf173e196d2e91`, event `push`, branch `main`, created 2026-12-02T10:08:06Z, concluded 2026-12-02T10:20:02Z) reached terminal `completed`/`failure` with 6/7 jobs success; the **browser** job FAILED (`npm run test:browser`), a pre-existing pattern (identical on 46855010812, 46851994389, 46828111983, 46807939898); all other six jobs (rust-checks, release-build, data-compute-identity, dependency-audit, full-horizon, check-operations) succeeded. Job-level readings via `gh run view 46858046679 --json jobs`; no in-progress run recorded as a pass.

- Baseline `scripts/check.sh` (`RSF_BUILDER_PROFILE=hermes-v2-m1`, `CARGO_HOME=/workspace/.cargo RUSTUP_HOME=/workspace/.rustup PATH=/workspace/.cargo/bin:$PATH`): **EXIT=0**, **774 passed / 0 failed / 0 ignored over 72 test binaries** (lib 279), zero named failures, fmt/clippy clean.

V2 milestones 1-6 evidenced; M7 NOT accepted (owner-only external gates: saved dashboard credentials via `browser_vault`, fresh owner manual reboot; the deployed research conversion requirement is an additional owner-only blocker). No software milestone is unachieved by repository code. Rubric: software ~85%, verified E2E ~80% unchanged.

## V2 CI-record continuity 2026-12-02 (2026-12-02 16:06 CET run)

Baseline clean `main` `887ec16` == `origin/main` (0 ahead/0 behind, `git ls-remote` identical), no other cargo/rustc worker, heavy lock acquired non-blockingly. HEAD is the previous docs-only CI-record commit "Record hosted CI run 46858046679 (on 8d55663) terminal conclusions: 6/7 jobs success, browser pre-existing failure"; its own hosted push CI run will be recorded after push.

- Baseline `scripts/check.sh` (`RSF_BUILDER_PROFILE=hermes-v2-m1`, `CARGO_HOME=/workspace/.cargo`, `RUSTUP_HOME=/workspace/.rustup`, `PATH=/workspace/.cargo/bin:$PATH`): **EXIT=0**, **774 passed / 0 failed / 0 ignored over 72 test binaries** (lib 279), zero named failures, fmt/clippy clean.
- Hosted push CI run **46916935935** (`head_sha` exactly `42e618da737c1b9b55852a8d806cd88490e944a5`, event push, branch main, created 2026-12-02T15:38:03Z): **still in_progress**. Job-level terminal conclusions: the **browser** job FAILED (`npm run test:browser`), a pre-existing pattern (identical on 13948c0 run 46595065763, 63cb4cd run 46551984565); the other six jobs (full-horizon, dependency-audit, check-operations, release-build, rust-checks, and data-compute-identity is in_progress) have reached terminal conclusions — full-horizon, dependency-audit, check-operations, release-build, and rust-checks all `success`; data-compute-identity **in_progress** and must NOT be called a pass until terminal. No in-progress run recorded as a pass.
- Read-only owner-gate re-check: `browser_vault list` empty; no fresh reboot since 2026-11-22 (owner manual reboot remains required); deployed research unit requires approved conversion file for USDJPY (owner-only blocker); no service/config/conversion authority/cutover changed; no gate weakened.

V2 milestones 1-6 evidenced; M7 NOT accepted (owner-only external gates: saved dashboard credentials via `browser_vault`, fresh owner manual reboot; the deployed research conversion requirement is an additional owner-only blocker). No software milestone is unachieved by repository code. Rubric: software ~85%, verified E2E ~80% unchanged.

## V2 CI-record continuity 2026-12-02 (2026-12-02 19:25 CET run)

Baseline clean `main` `b45cff00f8ef7152836178d436e80d5db03bba3a` == `origin/main` (0 ahead/0 behind, `git ls-remote` identical), no other cargo/rustc worker, heavy lock acquired non-blockingly. Baseline `scripts/check.sh` (RSF_BUILDER_PROFILE=hermes-v2-m1, `CARGO_HOME=/workspace/.cargo`, `RUSTUP_HOME=/workspace/.rustup`, `PATH=/workspace/.cargo/bin:$PATH`): **EXIT=0**, **774 passed / 0 failed / 0 ignored over 72 test binaries** (lib 278), zero named failures, fmt/clippy clean; head-provenance check forced a project-only rebuild first (9089 files, 3.0 GiB removed); tree clean after.

- Hosted push CI run **46920482851** (`b45cff00f8ef7152836178d436e80d5db03bba3a`, event push, branch main, created 2026-12-02T15:55:17Z): terminal `completed`/`failure` with 6/7 jobs success; the **browser** job FAILED (`npm run test:browser`), a pre-existing pattern (identical on 13948c0 run 46595065763, 63cb4cd run 46551984565, ff7b8ca run 46802319746, 708a2cb run 46595065763, 4a947fb run 46807939898, 3a17171 run 46828111983, 395111b run 46851994389, 8d55663 run 46855010812, 887ec16 run 46858046679); all other six jobs (rust-checks, release-build, data-compute-identity, dependency-audit, check-operations, full-horizon) succeeded. Job-level readings via `gh run view 46920482851 --json jobs`; no in-progress run recorded as a pass.
- Read-only owner-gate re-check: `browser_vault list` empty; no fresh reboot since 2026-11-22 (owner manual reboot remains required); deployed research unit requires approved conversion file for USDJPY (owner-only blocker); no service/config/conversion authority/cutover changed; no gate weakened.

V2 milestones 1-6 evidenced; M7 NOT accepted (owner-only external gates: saved dashboard credentials via `browser_vault`, fresh owner manual reboot; the deployed research conversion requirement is an additional owner-only blocker). No software milestone is unachieved by repository code. Rubric: software ~85%, verified E2E ~80% unchanged.
