# P0 CI-gate repair (2026-11-30 continuity run)

## Baseline and discovery

Starting `main` HEAD `111fb0b94d9f7d99a206703c1effc10b184d1c1b` == `origin/main`
(0 ahead/0 behind). Hard guards passed: no other `cargo`/`rustc` worker beyond
this agent's shell, `git status --porcelain` empty, heavy lock acquired
non-blockingly, branch `main`. This HEAD and its parent `c93c5a3` were pushed
without a passing hosted `rust-checks` job:

- run **46325446885** (head `111fb0b`, push, created 2026-11-29T23:50:14Z):
  `rust-checks` concluded `failure` at 23:50:41Z; the other six jobs
  (`full-horizon`, `data-compute-identity`, `browser`, `release-build`,
  `check-operations`, `dependency-audit`) concluded `success`.
- run **46320488946** (head `c93c5a3`, push, created 2026-11-29T22:55:56Z):
  same shape — `rust-checks` `failure`, six jobs `success`.

Both failures were fast (16-23 s), i.e. compile/gate failures, not test
failures. Local baseline `sh scripts/check.sh`
(`RSF_BUILDER_PROFILE=hermes-v2-m1`, CARGO_HOME/RUSTUP_HOME/PATH activated)
EXIT=1 at `cargo fmt --all -- --check` (START 01:16:26Z, END 01:16:28Z). Because
the fmt gate stopped first, neither local nor hosted CI had exercised clippy or
the test suite on these two P0 commits.

## Defects found (all in the two pushed P0 commits)

1. **Unformatted Rust** in `src/main.rs`, `src/research.rs` and seven `tests/*.rs`
   files — fails `cargo fmt --all -- --check` (hosted `rust-checks`).
2. **Dead code**: `research::candles_for_session_day` was added by `111fb0b`
   but never called. `cargo clippy --locked --all-targets -- -D warnings`
   fails with `-D dead-code`.
3. **Missing field**: the new `research::Input.concatenated` field was added
   by `111fb0b` but four benchmark constructors were not updated:
   `benches/{indexed_factory,storage_pipeline,batch,proof_screen}.rs`
   (`E0063: missing field concatenated`).
4. **Clippy lints** in `src/main.rs` concatenation code: `collapsible_if`,
   `unnecessary_map_or`, `unnecessary_sort_by`.

## Fixes applied (behaviour-preserving)

- `cargo fmt --all` applied rustfmt to all affected files; `cargo fmt --all -- --check` EXIT=0.
- Removed the unwired `candles_for_session_day` helper (no caller; no behaviour change).
- Added `concatenated: false` to the four benchmark `Input` constructors.
- Applied clippy's exact suggestions: collapsed the nested `if let` into an
  edition-2024 let-chain, `map_or(false, ..)` -> `is_some_and(..)`, and
  `sort_by(|a,b| ..cmp(..))` -> `sort_by_key(..)`. All are semantics-preserving.

No financial, scientific, provenance, data-scope or security rule was changed.
The corpus remains `REAL_STRUCTURALLY_VALID`, `eligibility = none`. The two P0
commits' actual behaviour changes (causal session-day, per-day checkpoint
decisions, provenance-preserving concatenation, separated event budgets) are
untouched by this repair.

## Regression test: failing-before / passing-after

Added `tests/research.rs::separated_event_budgets_are_all_enforced`, which pins
all four separated budgets (`max_corpus_events`, `max_evaluation_events`,
`max_memory_events`, `max_batch_events`), their bounds and ordering
(`evaluation <= corpus`, `batch <= memory`), plus a positive control. The P0.1
budget separation previously had no direct test and was never CI-validated.

- RED: temporarily removing the `max_evaluation_events > max_corpus_events`
  guard from `Driver::open` made the new test FAIL (EXIT=101,
  `malformed separated event budget was admitted` at `tests/research.rs:462`).
- GREEN: guard restored byte-for-byte; focused `cargo test --locked --test
  research separated_event_budgets_are_all_enforced` passed 1/1 (EXIT=0).

## Verification results

- `cargo fmt --all -- --check`: EXIT=0.
- `cargo clippy --locked --all-targets -- -D warnings`: EXIT=0 (`Finished dev profile`).
- `cargo test --locked --lib --bins --tests` on the repaired tree before adding
  the new test: EXIT=0, **765 passed / 0 failed / 0 ignored** over **72 binaries**
  (01:20:06Z-01:30:11Z).
- Focused new regression test: 1/1 PASS after restore.
- Full `sh scripts/check.sh` on the final tree: **EXIT=0**, 01:31:53Z-01:41:54Z,
  **766 passed / 0 failed / 0 ignored** over **72 binaries**, zero named
  failures; includes `separated_event_budgets_are_all_enforced ... ok`.
- Hosted CI on the repaired commit: run **46336460226** (head_sha exactly
  `d94f99f5acb2b7dbace59dee52e5a6774bbf5844`, event `push`, created
  2026-11-30T01:42:23Z, concluded/updated 02:01:09Z) terminal
  `completed`/`success` on all 7 jobs: rust-checks 01:45:06Z, release-build
  01:45:46Z, check-operations 01:45:57Z, browser 01:46:10Z, dependency-audit
  01:46:23Z, full-horizon 01:46:42Z, data-compute-identity 02:01:09Z (last).
  Every job read via `gh run view 46336460226 --json jobs`; the slowest was
  never called a pass while `in_progress`.

## Scope

This is a build-gate correctness repair, not a new milestone and not a
qualification. V2 milestones 1-6 remain evidenced; milestone 7 (VPS acceptance)
remains NOT accepted (owner-only external evidence gates). No service, config,
conversion authority, cutover, market data or gate was changed.
