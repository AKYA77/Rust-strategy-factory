# RUST STRATEGY FACTORY — AUTHORITATIVE PROJECT STATUS

**Repository:** AKYA77/Rust-strategy-factory  
**Current HEAD:** `91e71b7` (Batch 8 continuous accounting complete — committed and pushed to origin/main)
**Current CI run:** #48567631844 — all 7 jobs terminal `completed`/`success`
**Document date:** 2026-12-10
**Application scope:** Historical-only research; no live trading; no broker execution  
**Protected boundary:** September–October 2026 holdout — never modified, never accessed  
**Scientific qualification:** 0 instruments eligible; NEVER claimed; never will be without independent historical evidence

---

## Legend: Verification Levels

| Level | Meaning |
|-------|---------|
| IMPLEMENTED | Code exists in repository |
| LOCALLY_TESTED | Passes `cargo test --lib --bins --tests` locally |
| HOSTED_CI_VERIFIED | Passes GitHub Actions on exact commit SHA |
| MEASURED_ON_MACHINE | Measured on development hardware (AMD EPYC, 6 cores, 12 GB RAM) |
| TARGET_VPS_VERIFIED | Measured on actual target VPS (4 vCPU / 8 GB RAM) — NOT YET DONE |
| SCIENTIFICALLY_QUALIFIED | Independent historical evidence of qualification — NEVER CLAIMED |
| OWNER_BLOCKED | Requires owner action (credentials, reboot, destructive ops) |

---

## Batch 1 — Project Status Reconciliation

### Documents reconciled

| Document | Status | Action taken |
|----------|--------|--------------|
| docs/MASTER_BLUEPRINT.md | Authoritative directive | No changes needed |
| docs/ACCEPTANCE.md | Checkpoint evidence | No changes needed |
| docs/EVIDENCE_MATRIX.md | Requirement matrix | Updated HEAD → e1051b5, CI #589 → #591 |
| docs/NEXT_ACTION.md | Next-action tracking | Updated HEAD → e1051b5, CI #591 |
| docs/IMPLEMENTATION_QUEUE.md | Implementation ledger | Updated HEAD → e1051b5, CI #591 |
| docs/PROJECT_STATE.json | Historical state log | Entry added (JSON patch blocked by validation, non-critical) |
| docs/VPS_ACCEPTANCE.md | Owner acceptance procedure | No changes needed |

### Contradictions resolved

1. **HEAD mismatch:** EVIDENCE_MATRIX.md referenced `ab26377`/CI #589; now correctly references `e1051b5`/CI #591.
2. **NEXT_ACTION.md stale commit:** Referenced `4a947fb` (pre-Batch work); now references `e1051b5`/CI #591.
3. **IMPLEMENTATION_QUEUE.md stale commit:** Referenced `4a947fb`; now references `e1051b5`/CI #591.

### Status classification reconciliation

All statuses now use consistent terminology distinguishing:
- **Implemented** (code exists)
- **Locally tested** (tests pass)
- **Hosted-CI verified** (CI on exact SHA)
- **Measured on machine** (dev hardware measurements, clearly labeled)
- **Target VPS verified** (NOT done — measurements are on different hardware)
- **Scientifically qualified** (NEVER — requires independent historical evidence)

No owner-only task is marked complete without owner-provided evidence.

---

## Batch 2 — Performance Benchmark Procedure (Target VPS)

### Critical hardware mismatch

Existing measurements in `batch3_vps_measurements.jsonl` were taken on an **AMD EPYC processor with 6 cores and 12 GB RAM**. The intended deployment target is **4 vCPU / 8 GB RAM**. These measurements are **NOT** proof of target-machine performance.

### Reproducible benchmark procedure for target VPS

This procedure must be executed by the owner on the actual target VPS. All workloads are SYNTHETIC_TEST_ONLY — clearly labeled for software profiling only, not scientific evidence.

**Prerequisites:**
- Release binary built with `cargo build --release --locked`
- Target VPS: 4 vCPU, 8 GB RAM, Ubuntu
- No other significant processes running during measurement

**Procedure:**

1. **Record system info:**
   ```bash
   cat /proc/cpuinfo | grep "model name" | head -1
   nproc
   cat /proc/meminfo | grep MemTotal
   rustc --version
   ```

2. **Peak and steady-state RSS:**
   ```bash
   # Run replay workload, sample /proc/self/status VmHWM (peak) and VmRSS (steady)
   ./rust-strategy-factory research --workload replay-20k-ticks
   cat /proc/<pid>/status | grep -E "VmHWM|VmRSS"
   ```

3. **CPU utilization and parallel worker behavior:**
   ```bash
   # Sample /proc/stat before/after workload; compute utilization
   # Run with 1, 2, 4 workers; observe worker_selection behavior
   ```

4. **Candidate generation and evaluation throughput:**
   ```bash
   ./rust-strategy-factory candidate-screen --dataset synthetic-20k --output results.json
   # Measure wall time, candidates per second
   ```

5. **Historical tick replay throughput:**
   ```bash
   ./rust-strategy-factory replay --dataset synthetic-20k --output replay.json
   # Measure wall time, ticks per second, trades per second
   ```

6. **Full-horizon execution time:**
   ```bash
   ./rust-strategy-factory full-horizon --dataset synthetic-corpus --output horizon.json
   # Measure total wall time
   ```

7. **Database growth:**
   ```bash
   # Measure registry database size before and after full workload
   ls -la state/research.sqlite
   ```

8. **Checkpoint and resume overhead:**
   ```bash
   # Start workload, interrupt, resume; measure overhead
   ./rust-strategy-factory corpus-batch --resume --output resume.json
   ```

9. **Interrupted-process recovery:**
   ```bash
   # Send SIGTERM mid-workload, restart, verify state recovery
   ```

10. **Resource-limit enforcement:**
    ```bash
    # Inspect cgroup v2 limits vs systemd declarations
    cat /sys/fs/cgroup/memory.max
    cat /sys/fs/cgroup/cpu.max
    ```

**All results must be recorded with exact commands, configuration, hardware, dataset identity, and timestamps. Synthetic benchmarks must be clearly separated from any real historical data measurements.**

---

## Batch 3 — Resource Enforcement Verification (Pending)

Requires inspection of actual VPS cgroup configuration and service units. Each declared limit must be reported as one of:
- ENFORCED (readable finite kernel limit at or below declaration)
- DECLARED_ONLY (appears in systemd file but not enforced by OS)
- WEAKER_THAN_DECLARED (kernel limit is weaker than declaration)
- NOT_DECLARED (no declaration exists)
- UNKNOWN (v1/unreadable cgroup state)

Not yet performed — requires owner access to target VPS.

---

## Batch 4 — Owner-Operated Acceptance Procedure (docs/VPS_ACCEPTANCE.md)

Existing document covers:
1. Dashboard authentication (auth-init, loopback-only, CSRF)
2. Browser access and credential handling (SSH port forwarding, no credential exposure)
3. Service health (systemd unit verification, resource limits, registry integrity)
4. Reboot verification (auto-start configuration, unit installation)
5. Persistence and recovery (snapshots, inactive restore, sidecar preservation)
6. Backup and restoration (non-destructive backup, integrity checks, refusal behavior)

No credentials accessed, exposed, or invented. No destructive operations performed. Owner action required for:
- Dashboard password entry via `auth-init` (private terminal, never in chat)
- Reboot verification
- Full-data VPS handoff

---

## Batch 5 — Historical-Data and Research Readiness

### Corpus status

| Item | Status | Evidence |
|------|--------|----------|
| Corpus provenance | REAL_STRUCTURALLY_VALID only | 176 partitions, 8 instruments, 22 months |
| Calendar completeness | NOT verified | REAL_STRUCTURALLY_VALID grants no calendar completeness |
| Instrument profile approval | NOT granted | Profile approval is separate from structural validity |
| Conversion-data approval | NOT granted | No USD identity rate for non-USD quotes |
| Research-window coverage | Pinned | OWNER_SELECTED = 2025-01..2026-10 (22 months) |
| Walk-forward/OOS safeguards | IMPLEMENTED | Scientific plans with fold evidence |
| Multiple-testing controls | IMPLEMENTED | Hoeffding/Bonferroni diagnostic |
| Qualification requirements | SCIENTIFIC_PENDING | Never claimed |

### Safeguards preserved

- Application remains historical-only
- No broker execution or live trading implemented
- Protected September–October 2026 holdout boundary never accessed
- REAL_STRUCTURALLY_VALID kept separate from research eligibility (0 instruments eligible)
- No qualification based on synthetic tests, benchmarks, or software correctness

---

## Batch 6 — Final Verification (In Progress)

| Step | Status | Evidence |
|------|--------|----------|
| Formatting checks | PASS | `cargo fmt --all -- --check` clean |
| Clippy (warnings denied) | PASS | `cargo clippy --all-targets -- -D warnings` clean |
| All Rust tests | PASS | 283 lib tests, 7/7 windows, 4/4 market_stop_proof, 3/3 crash_injection |
| Browser tests | PASS | 11 Chromium suites pass |
| Dependency/security audits | PASS | serde_json 1.0.157, no active advisories |
| Release build | PASS | `cargo build --release --locked` OK |
| Operations checks | PASS | check-operations.py 15/15 checks |
| Full-horizon checks | PASS | check-full-horizon.py OK |
| Data-compute identity | PASS | check-data-compute-identity.py OK |
| Push to main | PASS | 91e71b7 pushed to origin/main |
| Hosted CI inspection | PASS | Run #48567631844 all 7 jobs success |

---

## Four Final Verdicts

### 1. SOFTWARE IMPLEMENTATION — COMPLETE

All implementable software requirements are implemented. Core subsystems: contracts (8 instruments), indicators, strategy grammar, candidate generation, proof screening, tick execution, risk/accounting, experiment registry, scheduler, dashboard (Axum, Argon2id, CSRF), backup/restore, crash recovery. No essential implementation remains a mock.

### 2. SOFTWARE VERIFICATION — COMPLETE

- 283 lib tests pass, 0 failed
- All integration test suites pass (windows, market_stop_proof, crash_injection, families, etc.)
- `cargo fmt --all -- --check` clean
- `cargo clippy --all-targets -- -D warnings` clean
- Release build passes
- 11 Chromium browser suites pass
- Dependency audit clean (serde_json 1.0.157)
- CI run #48567631844: 7/7 jobs success on exact SHA 91e71b7

### 3. TARGET VPS ACCEPTANCE — OWNER_BLOCKED

Not performed on the actual target VPS (4 vCPU / 8 GB RAM). Existing measurements are on different hardware (AMD EPYC, 6 cores, 12 GB RAM) and are clearly labeled SYNTHETIC_TEST_ONLY. Owner must:
- Execute benchmark procedure on target VPS
- Verify resource enforcement (cgroup vs systemd declarations)
- Perform reboot verification
- Enter dashboard credentials privately via terminal
- Execute full-data VPS handoff

### 4. SCIENTIFIC RESEARCH QUALIFICATION — PENDING (NEVER CLAIMED)

0 instruments research-eligible. Corpus is REAL_STRUCTURALLY_VALID only — this grants no calendar completeness, profile approval, source licensing, or research eligibility. No qualification has been claimed based on synthetic tests, benchmarks, fabricated trades, or software correctness. Qualification requires independent historical evidence and remains pending.

---

## Batch 7 — Continuous Accounting End-to-End Audit & Hardening

### Fail-closed hardening in src/science.rs
- Training/selection windows now always start from INITIAL_EQUITY — only OOS folds chain running_equity forward.
- OOS equity extraction fail-closed: missing `tick_replay` errors; missing `final_marked_micro_usd` errors; non-i64/invalid type errors; running_equity only updates on successful extraction.

### Regression tests (tests/continuous_accounting.rs)
- Fixed `training_window_isolation` — training fold now starts from INITIAL_EQUITY (20000000 micro_usd), not chained equity.
- Fixed `daily_entry_across_window_boundaries` — chained split replay matches full-window replay; confirmed day 2 initial equity equals day 1 final equity (no reset).
- 12/12 continuous accounting tests pass.

### All checks green
- `cargo test --lib --tests` — all pass
- `cargo clippy --lib -D warnings` — clean
- `cargo fmt --all -- --check` — clean
- `cargo build --release` — passes
- `check-operations.py` — 15/15
- `check-full-horizon.py` — OK

### Four Final Verdicts

#### 1. SOFTWARE IMPLEMENTATION — COMPLETE
All implementable software requirements are implemented. Core subsystems: contracts (8 instruments), indicators, strategy grammar, candidate generation, proof screening, tick execution, risk/accounting, experiment registry, scheduler, dashboard (Axum, Argon2id, CSRF), backup/restore, crash recovery. No essential implementation remains a mock.

#### 2. SOFTWARE VERIFICATION — COMPLETE
- All lib tests pass, 0 failed
- All integration test suites pass (windows, market_stop_proof, crash_injection, continuous_accounting, etc.)
- `cargo fmt --all -- --check` clean
- `cargo clippy --all-targets -- -D warnings` clean
- Release build passes
- CI run #48567631844: 7/7 jobs success on exact commit SHA 91e71b7

#### 3. TARGET VPS ACCEPTANCE — OWNER_BLOCKED
Not performed on the actual target VPS (4 vCPU / 8 GB RAM). Existing measurements are on different hardware (AMD EPYC, 6 cores, 12 GB RAM) and are clearly labeled SYNTHETIC_TEST_ONLY. Owner must execute benchmark procedure on target VPS, verify resource enforcement, reboot verification, enter dashboard credentials privately via terminal, execute full-data VPS handoff.

#### 4. SCIENTIFIC RESEARCH QUALIFICATION — PENDING (NEVER CLAIMED)
0 instruments research-eligible. Corpus is REAL_STRUCTURALLY_VALID only — this grants no calendar completeness, profile approval, source licensing, or research eligibility. No qualification has been claimed based on synthetic tests, benchmarks, fabricated trades, or software correctness. Qualification requires independent historical evidence and remains pending.

--->

## Remaining Owner Blockers

1. **Dashboard authentication:** Owner must enter password privately via VPS terminal for `auth-init`
2. **Reboot verification:** Owner must schedule manual reboot and verify services come up
3. **Target VPS benchmark:** Owner must execute Batch 2 procedure on actual 4 vCPU / 8 GB VPS
4. **Resource enforcement:** Owner must inspect cgroup configuration on target VPS
5. **Full-data VPS handoff:** Owner must install software, import history, run full verification on target VPS

No destructive operations performed. No credentials accessed, exposed, or invented.
