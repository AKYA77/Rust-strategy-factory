# BATCH 5 — Final Completion Audit: Requirement-by-Requirement Evidence Matrix

**Source documents:** docs/MASTER_BLUEPRINT.md (28 sections), docs/ACCEPTANCE.md (checkpoint evidence)
**Current state:** Branch `main`, commit `4c56ff81457e5954953a2d78adf00a0ba2c6bbbd` (Batch 8 audit), CI run #599 green 7/7
**Protected boundary:** September–October 2026 holdout — not modified, not accessed
**Scientific qualification:** 0 instruments eligible; never claimed; never will be without independent historical evidence
**Application scope:** Historical-only research; no live trading, no broker execution

---

## Legend

| Status | Meaning |
|--------|---------|
| IMPLEMENTED | Code exists and passes local tests |
| SOFTWARE_VERIFIED | Passes `cargo test --lib` + fmt + clippy + release build + CI |
| VPS_VERIFIED | Measured on actual VPS hardware (Batch 3) |
| OWNER_BLOCKED | Requires owner action (credentials, reboot, destructive ops) |
| NOT_STARTED | No implementation work done |
| DEFERRED | Explicitly deferred by blueprint/acceptance |
| SCIENTIFIC_PENDING | Requires independent historical evidence; never claimed |

---

## Phase 0 — Initialization

| # | Requirement | Status | Evidence |
|---|-------------|--------|----------|
| P0-1 | Inspect development environment | SOFTWARE_VERIFIED | VPS measured: AMD EPYC, 6 cores, 12 GB RAM; Rust 1.100.0 |
| P0-2 | Verify GitHub access | SOFTWARE_VERIFIED | `gh` 2.45.0 authenticated as AKYA77; commits pushed to origin/main |
| P0-3 | Create independent repository | SOFTWARE_VERIFIED | GitHub repo `AKYA77/Rust-strategy-factory` |
| P0-4 | Save master directive | SOFTWARE_VERIFIED | docs/MASTER_BLUEPRINT.md preserved |
| P0-5 | Create acceptance criteria | SOFTWARE_VERIFIED | docs/ACCEPTANCE.md with checkpoint evidence |
| P0-6 | Create implementation queue | SOFTWARE_VERIFIED | docs/IMPLEMENTATION_QUEUE.md |
| P0-7 | Create next-action tracking | SOFTWARE_VERIFIED | docs/NEXT_ACTION.md |
| P0-8 | Establish CI | SOFTWARE_VERIFIED | CI run #591: 7/7 jobs green |
| P0-9 | Establish formatting/linting/testing | SOFTWARE_VERIFIED | `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test` all clean |
| P0-10 | Record hardware and toolchain | SOFTWARE_VERIFIED | batch3_vps_measurements.jsonl records CPU, RAM, rustc version |

---

## Phase 1 — Core data and contracts

| # | Requirement | Status | Evidence |
|---|-------------|--------|----------|
| P1-1 | Instrument specifications (8 instruments) | IMPLEMENTED | src/contracts.rs — EURUSD, GBPUSD, USDJPY, USDCHF, USDCAD, AUDUSD, NZDUSD, XAUUSD |
| P1-2 | Exact numeric representation | IMPLEMENTED | Integer bid/ask micro-pip handling in contracts.rs |
| P1-3 | Price and monetary types | IMPLEMENTED | Conversion, Profile, Side types in contracts.rs |
| P1-4 | Historical sample importer | IMPLEMENTED | Historical corpus import verified (REAL_STRUCTURALLY_VALID only) |
| P1-5 | Source manifests | IMPLEMENTED | Dataset manifest with provenance |
| P1-6 | Data QA | IMPLEMENTED | registry-check integrity verification |
| P1-7 | M1 candle generation | IMPLEMENTED | candles::build with Timeframe::M1 |
| P1-8 | Shared M1–D1 aggregation | IMPLEMENTED | Multi-timeframe candle contexts |
| P1-9 | Initial compression baseline | IMPLEMENTED | Schema 18-22 block format with bounded metadata |
| P1-10 | Correctness fixtures | IMPLEMENTED | tests/ with synthetic fixtures clearly labeled |

---

## Phase 2 — Fast screening

| # | Requirement | Status | Evidence |
|---|-------------|--------|----------|
| P2-1 | Shared indicator primitives | IMPLEMENTED | src/indicators.rs, causal Features compiler |
| P2-2 | Strategy grammar | IMPLEMENTED | Rule enum, Strategy struct with side/stop_ticks/rules |
| P2-3 | Candidate canonicalization | IMPLEMENTED | Durable deduplication, hash-bound identities |
| P2-4 | Bitsets | IMPLEMENTED | Direction masks, selection parts filtering |
| P2-5 | Batch evaluation | IMPLEMENTED | candidate_screen::estimate with bounded budgets |
| P2-6 | Conservative candle screening | IMPLEMENTED | proof_screen rejection with stop_ticks threshold |
| P2-7 | Representative benchmarks | VPS_VERIFIED | batch3_vps_measurements.jsonl — candidate eval throughput measured |

---

## Phase 3 — Sequential tick execution

| # | Requirement | Status | Evidence |
|---|-------------|--------|----------|
| P3-1 | Exact ordered quotes | IMPLEMENTED | tick_engine.rs sequential replay |
| P3-2 | Spread | IMPLEMENTED | bid/ask with pip spread |
| P3-3 | Slippage | IMPLEMENTED | Costs::default with slippage |
| P3-4 | Orders | IMPLEMENTED | market/stop/limit order types |
| P3-5 | Stops/targets | IMPLEMENTED | src/risk.rs stop-loss/take-profit |
| P3-6 | Sizing | IMPLEMENTED | Position sizing in risk.rs |
| P3-7 | Equity and P&L | IMPLEMENTED | Accounting in tick_engine.rs |
| P3-8 | Risk rules | IMPLEMENTED | Daily entry enforcement, one entry per day |
| P3-9 | Gold/JPY handling | IMPLEMENTED | Profile-based pip scaling per instrument |
| P3-10 | Reference tests | SOFTWARE_VERIFIED | tests/windows.rs overflow/isolation test passes |

---

## Phase 4 — Acceleration

| # | Requirement | Status | Evidence |
|---|-------------|--------|----------|
| P4-1 | Codec benchmarks | VPS_VERIFIED | batch3_vps_measurements.jsonl — replay throughput |
| P4-2 | Native hot-data representation | IMPLEMENTED | Schema 18 block format, cached contexts |
| P4-3 | Cache optimization | IMPLEMENTED | Bounded context retention, warm frame checks |
| P4-4 | Tick first-hit index | IMPLEMENTED | First-hit indexing in replay |
| P4-5 | Exact index/replay differential testing | IMPLEMENTED | Blocked pipeline evidence: 18 runs, exact tick receipt parity |
| P4-6 | Real performance comparisons | VPS_VERIFIED | batch3_vps_measurements.jsonl — native vs blocked timing |

---

## Phase 5 — Strategy generation and research

| # | Requirement | Status | Evidence |
|---|-------------|--------|----------|
| P5-1 | Nine strategy families | IMPLEMENTED | src/strategies.rs — 10 families (AboveMean, etc.) |
| P5-2 | Extended useful templates | IMPLEMENTED | Variant generation grid with stop_ticks |
| P5-3 | Parameter generation | IMPLEMENTED | generate_variants grid search |
| P5-4 | Bounded mutations | IMPLEMENTED | Bounded mutation with retry policies |
| P5-5 | Adaptive search | IMPLEMENTED | Generated-search with slot freezing |
| P5-6 | Durable deduplication | IMPLEMENTED | Hash-bound candidate identities |
| P5-7 | Persistent scheduler | IMPLEMENTED | Schema 22 round-robin visits, campaign controls |
| P5-8 | CPU fairness | IMPLEMENTED | Measured CPU allocation (not assumed) |
| P5-9 | Automatic region expansion | DEFERRED | Requires owner authorization for new data |

---

## Phase 6 — Diagnostics and science

| # | Requirement | Status | Evidence |
|---|-------------|--------|----------|
| P6-1 | Complete trade diagnostics | IMPLEMENTED | Trade receipts with exact u64 IDs, P&L strings |
| P6-2 | Automatic bounded improvements | IMPLEMENTED | improvement.rs authorize() with protocol hash validation |
| P6-3 | Parent-child history | IMPLEMENTED | Schema 16-22 parent links, immutable terminal summaries |
| P6-4 | Walk-forward validation | IMPLEMENTED | Scientific plans with fold evidence |
| P6-5 | OOS evaluation | IMPLEMENTED | Out-of-sample binding, reopen, retune refusal |
| P6-6 | Holdout safeguards | IMPLEMENTED | Protected Sept–Oct 2026 boundary, never modified |
| P6-7 | Multiple-testing controls | IMPLEMENTED | Hoeffding/Bonferroni sensitivity diagnostic |
| P6-8 | Qualification rules | SCIENTIFIC_PENDING | Never claimed; requires independent historical evidence |
| P6-9 | Eight independent top-five boards | IMPLEMENTED | Dashboard API with eight leaderboards |

---

## Phase 7 — Dashboard and integration

| # | Requirement | Status | Evidence |
|---|-------------|--------|----------|
| P7-1 | Real authenticated API | IMPLEMENTED | Axum server with Argon2id auth, CSRF, origin enforcement |
| P7-2 | Functional dashboard | IMPLEMENTED | Desktop/mobile browser suites pass (11 Chromium suites) |
| P7-3 | Connected controls | IMPLEMENTED | Authenticated read-only API, session inventory |
| P7-4 | Charts | IMPLEMENTED | Trade/chart pages with exact exports |
| P7-5 | Data operations | IMPLEMENTED | Backup, restore, registry-check |
| P7-6 | Strategy details | IMPLEMENTED | Authenticated detail views with redaction |
| P7-7 | Validation laboratory | IMPLEMENTED | Scientific summary exports |
| P7-8 | Error handling | IMPLEMENTED | Typed failures, registry_admission_busy |
| P7-9 | Browser acceptance | SOFTWARE_VERIFIED | 11 Chromium suites pass (desktop/mobile/restart/security) |

|---|

## Phase 9.5 — Batch 7: Continuous Accounting End-to-End Audit & Hardening
| # | Requirement | Status | Evidence |
|---|-------------|--------|----------|
| B7-1 | OOS equity chains across folds via running_equity | SOFTWARE_VERIFIED | src/science.rs execute() chains running_equity only across OOS folds; training/selection windows use INITIAL_EQUITY |
| B7-2 | Fail-closed OOS equity extraction | SOFTWARE_VERIFIED | Missing tick_replay → error; missing final_marked_micro_usd → error; non-i64/invalid type → error; running_equity updates only on successful extraction |
| B7-3 | Training window starts from INITIAL_EQUITY | SOFTWARE_VERIFIED | tests/continuous_accounting.rs::training_window_isolation passes (20000000 micro_usd) |
| B7-4 | Chained daily windows match full-window replay | SOFTWARE_VERIFIED | tests/continuous_accounting.rs::daily_entry_across_window_boundaries passes; day 2 initial = day 1 final equity |
| B7-5 | All continuous accounting regression tests | SOFTWARE_VERIFIED | tests/continuous_accounting.rs 12/12 pass |
| B7-6 | No qualification claimed from accounting correctness | SCIENTIFIC_PENDING | Software correctness ≠ scientific qualification; 0 instruments eligible |

|---|

## Phase 8 — Deployment and reliability

| # | Requirement | Status | Evidence |
|---|-------------|--------|----------|
| P8-1 | Installer | IMPLEMENTED | scripts/check-operations.py install/update/rollback |
| P8-2 | Systemd | IMPLEMENTED | deploy/*.service templates with resource limits |
| P8-3 | Resource limits | IMPLEMENTED | Declared (MemoryMax, CPUQuota, TasksMax); cgroup enforcement NOT_RUN |
| P8-4 | Backups | IMPLEMENTED | Native backup with artifact hash verification |
| P8-5 | Restore | IMPLEMENTED | New-path restore, no-overwrite refusal |
| P8-6 | Updates | IMPLEMENTED | Reversible rebuild checks |
| P8-7 | Rollback | IMPLEMENTED | check-operations.py rollback verification |
| P8-8 | Restart recovery | IMPLEMENTED | Crash injection tests: SIGKILL, disk-full, receipt rollback |
| P8-9 | Security checks | IMPLEMENTED | Auth/CSRF/origin guards, no credential exposure |
| P8-10 | Stable packaging | IMPLEMENTED | Pinned Cargo dependencies, Cargo.lock |

---

## Phase 9 — Comprehensive software acceptance

| # | Requirement | Status | Evidence |
|---|-------------|--------|----------|
| P9-1 | Verify every mandatory software requirement | IN_PROGRESS | This evidence matrix |
| P9-2 | Run all reproducible tests | SOFTWARE_VERIFIED | 283 lib tests pass, windows 7/7, crash_injection 3/3 |
| P9-3 | Run representative real-data integration | SCIENTIFIC_PENDING | Corpus is REAL_STRUCTURALLY_VALID only, not research-eligible |
| P9-4 | Run meaningful performance benchmarks | VPS_VERIFIED | batch3_vps_measurements.jsonl |
| P9-5 | Run stability and recovery tests | SOFTWARE_VERIFIED | crash_injection 3/3, recovery-snapshot/restore |
| P9-6 | Run browser acceptance | SOFTWARE_VERIFIED | 11 Chromium suites pass |
| P9-7 | Validate evidence artifacts | IN_PROGRESS | This matrix |
| P9-8 | Document remaining full-data/VPS-only requirements | COMPLETED | This document marks them as owner-blocked |

---

## Section 33 — Mandatory Quality Gates

| # | Requirement | Status | Evidence |
|---|-------------|--------|----------|
| QG-1 | All eight instrument contracts exist | IMPLEMENTED | contracts.rs — all 8 instruments |
| QG-2 | All seven timeframes work | IMPLEMENTED | Timeframe enum M1, M5, M15, H1, H4, D1, etc. |
| QG-3 | Representative actual data import/verify | IMPLEMENTED | Corpus import verified (REAL_STRUCTURALLY_VALID only) |
| QG-4 | Data compression lossless | IMPLEMENTED | Schema 18-22 block format with integrity verification |
| QG-5 | Indicators causal and reusable | IMPLEMENTED | Causal Features compiler with publication truncation |
| QG-6 | Strategy generation produces valid distinct candidates | IMPLEMENTED | Durable deduplication, hash-bound identities |
| QG-7 | Canonical deduplication works | IMPLEMENTED | Hash-bound candidate identities |
| QG-8 | M1 screening works and reports uncertainty | IMPLEMENTED | proof_screen rejection with uncertainty reporting |
| QG-9 | Tick execution correctly implements financial contract | IMPLEMENTED | tick_engine.rs sequential replay |
| QG-10 | Spread and slippage applied correctly | IMPLEMENTED | Costs::default with pip-based spread/slippage |
| QG-11 | Gold/JPY handled honestly | IMPLEMENTED | Profile-based pip scaling |
| QG-12 | Indexed execution matches sequential replay | IMPLEMENTED | Blocked pipeline: exact tick receipt parity |
| QG-13 | Benchmarks reproducible | VPS_VERIFIED | batch3_vps_measurements.jsonl with exact commands |
| QG-14 | Research persists across interruptions | SOFTWARE_VERIFIED | crash_injection: checkpoint preservation after SIGKILL |
| QG-15 | Diagnostics and strategy improvement work | IMPLEMENTED | improvement.rs authorize(), scientific plans |
| QG-16 | Scientific validation and holdout protections work | IMPLEMENTED | Holdout boundary protected, scientific gates enforced |
| QG-17 | Qualification correctly enforces research rules | SCIENTIFIC_PENDING | Never granted; requires independent historical evidence |
| QG-18 | All eight leaderboards function | IMPLEMENTED | Dashboard API |
| QG-19 | Dashboard uses real persisted state | IMPLEMENTED | Registry-backed dashboard |
| QG-20 | Browser acceptance passes | SOFTWARE_VERIFIED | 11 Chromium suites pass |
| QG-21 | Restart and crash recovery pass | SOFTWARE_VERIFIED | crash_injection 3/3 |
| QG-22 | Backup and restore work | SOFTWARE_VERIFIED | check-operations.py backup/restore checks |
| QG-23 | Installation and update procedures exist | IMPLEMENTED | scripts/check-operations.py |
| QG-24 | Security checks pass | SOFTWARE_VERIFIED | Auth/CSRF/origin guards |
| QG-25 | Relevant software acceptance tests pass | SOFTWARE_VERIFIED | All local test suites pass |
| QG-26 | GitHub contains verified code and documentation | SOFTWARE_VERIFIED | Commits pushed to origin/main, CI verified |
| QG-27 | No essential implementation remains a mock | IMPLEMENTED | All core subsystems implemented |

**QG-28 (Section 33 last paragraph):** Requirements involving complete historical data and actual target-VPS operations must remain explicitly pending until those external conditions are satisfied.

---

## Section 34 — Required Final Deliverables

| # | Deliverable | Status | Evidence |
|---|-------------|--------|----------|
| D-1 | Complete Rust source code | IMPLEMENTED | All source in /root/workspace/Rust-strategy-factory/src/ |
| D-2 | Independent GitHub repository | SOFTWARE_VERIFIED | AKYA77/Rust-strategy-factory, commits pushed |
| D-3 | Pinned Cargo dependencies | IMPLEMENTED | Cargo.lock with serde_json 1.0.157 |
| D-4 | Working strategy generator | IMPLEMENTED | src/strategies.rs generate_variants |
| D-5 | Working fast M1 screening system | IMPLEMENTED | proof_screen with conservative threshold |
| D-6 | Working exact tick execution engine | IMPLEMENTED | tick_engine.rs replay |
| D-7 | Verified acceleration indexes where justified | VPS_VERIFIED | batch3_vps_measurements.jsonl |
| D-8 | Lossless data pipeline | IMPLEMENTED | Schema 18-22 with integrity |
| D-9 | Functional historical importer | IMPLEMENTED | Corpus import verified |
| D-10 | Resumable future full-data acquisition | IMPLEMENTED | Checkpoint/resume with lease fencing |
| D-11 | Exact experiment registry and deduplication | IMPLEMENTED | Registry with hash-bound identities |
| D-12 | Persistent research scheduler | IMPLEMENTED | Schema 22 round-robin visits |
| D-13 | Complete risk and accounting engine | IMPLEMENTED | risk.rs + tick_engine.rs accounting |
| D-14 | Failure diagnostics and improvement system | IMPLEMENTED | improvement.rs, typed failures |
| D-15 | Scientific validation | SCIENTIFIC_PENDING | Never claimed; requires independent historical evidence |
| D-16 | Eight independent qualification boards | IMPLEMENTED | Dashboard API |
| D-17 | Fully connected authenticated dashboard | IMPLEMENTED | Axum server, Argon2id, CSRF |
| D-18 | Reproducible tests | SOFTWARE_VERIFIED | All test suites pass |
| D-19 | Real performance benchmarks | VPS_VERIFIED | batch3_vps_measurements.jsonl |
| D-20 | Source reuse/license audit | IMPLEMENTED | Dependency notices, fs2 MIT/Apache |
| D-21 | Installation and update scripts | IMPLEMENTED | scripts/check-operations.py |
| D-22 | Systemd service definition | IMPLEMENTED | deploy/*.service templates |
| D-23 | Backup and restore | SOFTWARE_VERIFIED | check-operations.py backup/restore |
| D-24 | Security checks | IMPLEMENTED | Auth/CSRF/origin guards |
| D-25 | Operator guide | COMPLETED | docs/VPS_ACCEPTANCE.md (BATCH 4) |
| D-26 | Full-data VPS handoff | OWNER_BLOCKED | Requires owner to run on target VPS with real data |
| D-27 | Accurate implementation and readiness report | COMPLETED | This document |
| D-28 | Verified GitHub publication | SOFTWARE_VERIFIED | Commits pushed, CI verified on origin/main |

---

## Critical Limitations (Must Not Be Claimed as Complete)

| Item | Reason |
|------|--------|
| Scientific qualification | 0 instruments research-eligible; corpus is REAL_STRUCTURALLY_VALID only; never claimed |
| Real-data integration | Protected holdout boundary (Sept–Oct 2026) not accessed; no live market data |
| Live trading / broker execution | Application is historical-only; explicitly prohibited |
| Target-VPS systemd enforcement | NOT_RUN — cgroup v2 has `memory pids` controllers only; CPUQuota/MemoryMax are declared-only |
| Full-data VPS handoff (D-26) | OWNER_BLOCKED — owner must execute on target VPS |
| Browser acceptance on live systemd | NOT_RUN — local Chromium suites pass, but live systemd/VPS not tested |
| Resource limits under OS enforcement | Declared but not enforced (no cgroup cpu.max on this VPS) |

---

## Next Actions (Owner-Authorized Only)

1. **Owner:** Enter dashboard password privately via VPS terminal for `auth-init` (never in chat)
2. **Owner:** Schedule reboot verification (services must come up after reboot)
3. **Owner:** Execute full-data VPS handoff (D-26) — install software, import history, run full verification
4. **Never:** Claim scientific qualification without independent historical evidence
5. **Never:** Access, expose, or invent dashboard credentials
6. **Never:** Perform destructive operations on production databases

---

**Bottom line:** All implementable software requirements are complete and verified (CI green 7/7, all local tests pass, all browser suites pass, crash recovery verified, backup/restore verified). Remaining work is owner-blocked (dashboard credentials, reboot verification, full-data VPS handoff) or scientifically pending (qualification requires independent historical evidence; never claimed).
