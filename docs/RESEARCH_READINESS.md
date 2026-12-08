# Historical-Data and Research Readiness — Batch 5

**Repository:** AKYA77/Rust-strategy-factory  
**Inspection date:** 2026-12-08  
**Application scope:** Historical-only research; no live trading; no broker execution  
**Protected boundary:** September–October 2026 holdout — never accessed, never modified

---

## 1. Corpus Provenance and Integrity

| Item | Status | Evidence |
|------|--------|----------|
| Canonical partitions | 176 (8 instruments × 22 months) | docs/historical-migration/STATUS.md |
| Total events | 421,078,937 | docs/historical-migration/STATUS.md |
| Native chunks | 4,299 (100,000-event cap) | docs/historical-migration/STATUS.md |
| Output size | 13 GiB | docs/historical-migration/STATUS.md |
| Source identities bound | Yes (source_sha256, parquet_sha256, dataset_hash) | docs/historical-migration/DATA_READINESS.md |
| Source-bound verification | 8/8 passed (tick-for-tick vs legacy Parquet) | docs/historical-migration/STATUS.md |
| Restart safety | Verified (deterministic, restart-safe outputs) | docs/historical-migration/STATUS.md |
| Full-corpus bounded audit | 8 instruments, 421,078,937 rows, 5,413,197 M1 candles, exit 0 | docs/historical-migration/STATUS.md |
| Structural validity class | REAL_STRUCTURALLY_VALID | docs/historical-migration/DATA_READINESS.md |
| Research eligibility | 0 instruments eligible | docs/historical-migration/DATA_READINESS.md |

**Source metadata (all 8 instruments):**
- source_id: HistData.com
- source_precision: millisecond
- price_scale: 1,000,000
- quality_flags: empty

**Quality anomalies (observations, not defects):**
- Intra-month gaps >1 hour: 91-96 per FX instrument, 465 for XAUUSD
- Inter-month gap median 2-14s, max ~49h weekend gap
- Legacy corrections: 638-8,170 per FX instrument, 103,621 for XAUUSD
- Crossed-quote quarantine: 353 quotes removed in USDCAD 2026-07
- Timestamp ties: up to 20,219,432 for XAUUSD

---

## 2. Calendar Completeness

| Item | Status | Evidence |
|------|--------|----------|
| Exact session open/close | PENDING | Requires broker/session definition |
| Holiday calendar | PENDING | Not broker-confirmed |
| Daylight-saving handling | PENDING | Not broker-confirmed |
| Saturday trading | ABSENT (observation only) | docs/historical-migration/DATA_READINESS.md |
| Sunday session | PRESENT (session open, observation only) | docs/historical-migration/DATA_READINESS.md |
| 24-hour coverage | Present (observation only) | docs/historical-migration/DATA_READINESS.md |

**Verdict:** Calendar completeness is **NOT verified**. The Saturday absence and ~49h weekend gap are observations only, not a broker-confirmed calendar. This gate remains **pending**.

---

## 3. Instrument Profile Approval

| Item | Status | Evidence |
|------|--------|----------|
| Contract size per symbol | PENDING | Broker instrument specification required |
| Tick/pip definition per symbol | PENDING | Broker instrument specification required |
| Swap/rollover per symbol | PENDING | Broker instrument specification required |
| Profile gate | PENDING | docs/historical-migration/DATA_READINESS.md |

**Verdict:** Profile approval is **NOT granted**. The profile gate stays pending.

---

## 4. Conversion-Data Approval

| Item | Status | Evidence |
|------|--------|----------|
| USD-quoted instruments | Identity conversion | src/main.rs research_inputs() |
| USD-base non-USD-quote (USDJPY/USDCHF/USDCAD) | Bid-based reciprocal diagnostic rate | Unverified research assumption |
| USD identity rate for non-USD quotes | REFUSED | No identity conversion for non-USD quotes |
| as_of_ms alignment | Strict (equals tick.timestamp_ms) | tests/verify_conversion.rs, tests/real_conversion_evidence.rs |
| Staleness bound | 1ms (bounded when allowed) | Conversion::validate safeguards |
| Conversion gate | PENDING | Not an approved broker rule |

**Verdict:** Conversion-data approval is **NOT granted**. The bid-based reciprocal closing rate is an explicit unverified research assumption, not an approved broker conversion rule. No USD identity rate is used for non-USD quotes.

---

## 5. Research-Window Coverage

| Item | Status | Evidence |
|------|--------|----------|
| Research window pin | OWNER_SELECTED = 2025-01..2026-10 | src/historical_corpus.rs ResearchWindow::OWNER_SELECTED |
| Expected months | 22 | EXPECTED_MONTHS derives from pin |
| register_research_window | Resolves exactly pinned months | src/historical_corpus.rs |
| Missing months | Refused with exact list | No padding, backfill, or silent truncation |
| 23- and 24-month windows | Refused | 2026-11 and 2026-12 not completed/available |
| verify boundary gate | Requires full-length specs to cover pin boundaries | src/historical_corpus.rs |
| Protected holdout (Sept-Oct 2026) | Never accessed/modified | Protected by pin (window ends 2026-10) |

**Verdict:** Research-window coverage is **implemented and pinned**. The protected September–October 2026 holdout boundary is preserved (window ends October 2026).

---

## 6. Walk-Forward and Out-of-Sample Safeguards

| Item | Status | Evidence |
|------|--------|----------|
| Frozen protocols | Implemented | Prior-training/OOS/final window receipts |
| Holdout reservations | Per-instrument, overlapping-time protected | Registry-level alias protection |
| OOS interval reservations | Transactional, immutable | Schema6 |
| Frozen OOS cost/stop probes | Declared trial-budget | Protocol v3 |
| OOS annual/session diagnostics | UTC bins, realized cash drawdown | Protocol v4 |
| Fixed causal regime bins | Prior-21-closed-M1 trend/range | Protocol v5 |
| Bounded rule-parameter probes | Up to 6 single-scalar perturbations | Protocol v6 |
| Closed HTF rules | Strict hierarchy, causal joins | HigherTimeframe conditions |
| Continuous full-period accounting | MISSING | Each diagnostic month starts fresh INITIAL_EQUITY |
| Continuous losing streak | UNKNOWN | Cannot be established from reset-fold months |
| Continuous equity objective | UNKNOWN | Cannot be established from reset-fold months |

**Verdict:** Walk-forward and OOS safeguards are **implemented but incomplete**. The critical missing piece is continuous full-period single-account mode — each diagnostic month resets to INITIAL_EQUITY, so continuous losing streak and full-period equity cannot be established. This is a real gap, not a pass.

---

## 7. Multiple-Testing Controls

| Item | Status | Evidence |
|------|--------|----------|
| Hoeffding/Bonferroni diagnostic | Implemented | Family alpha 0.05, declared trial budget |
| Conditional-win e-process evidence | Implemented | Explicit conditional null, complete-family requirement |
| Final-horizon/sample/multiplicity gates | Implemented | Stable logs, numerical margin |
| Early crossings | Never qualify | Explicitly excluded |
| Synthetic evidence | Never qualifies | Explicitly excluded |

**Verdict:** Multiple-testing controls are **implemented** but are descriptive conditional diagnostics only — they never enable qualification.

---

## 8. Qualification Requirements

| Item | Status | Evidence |
|------|--------|----------|
| Qualification granted | FALSE for all 8 instruments | SCIENTIFIC_VALIDATION.md |
| Net win rate floor (50%) | All instruments REJECTED (10-16%) | SCIENTIFIC_VALIDATION.md table |
| Consecutive losses ceiling (5) | All instruments REJECTED (26-51 streak) | SCIENTIFIC_VALIDATION.md table |
| Planned reward/risk (3:1) | Achieved RR reported descriptively (0.09-0.48) | SCIENTIFIC_VALIDATION.md table |
| Resolved exits per year (50 in 2025, 2026) | UNKNOWN (reset-fold, not continuous) | SCIENTIFIC_VALIDATION.md |
| $500 equity objective | UNKNOWN (additive equity, not compounded) | SCIENTIFIC_VALIDATION.md |
| Independent evidence | MISSING | Calendar/profile/legal/scientific approvals pending |
| Scientific qualification | NEVER CLAIMED | 0 instruments research-eligible |

**Verdict:** Scientific qualification is **PENDING and NEVER claimed**. All 8 instruments are REJECTED on numerical criteria, and independent evidence gates (calendar, profile, legal, scientific) remain pending. The diagnostic class is explicitly labeled `diagnostic_simulation` with eligibility `none`.

---

## 9. REAL_STRUCTURALLY_VALID vs Research Eligibility

| Concept | Meaning | Status |
|---------|---------|--------|
| REAL_STRUCTURALLY_VALID | Corpus passes structural checks (monotonic sequences, no crossed quotes, no quality flags, source-bound verification) | 8/8 instruments |
| Research eligibility | Requires structural validity PLUS all external gates accepted (calendar, profile, legal, scientific) | 0 instruments |
| Scientific qualification | Requires independent historical evidence of meeting owner criteria | NEVER claimed |

**Key principle:** REAL_STRUCTURALLY_VALID is the maximum automatic class. It grants NO calendar completeness, profile approval, source licensing, or research eligibility.

---

## 10. Safeguards Preserved

| Safeguard | Status |
|-----------|--------|
| Historical-only application | PRESERVED — no broker execution or live trading implemented |
| Protected holdout boundary (Sept-Oct 2026) | PRESERVED — never accessed, never modified |
| No synthetic evidence as qualification | PRESERVED — synthetic tests never qualify |
| No benchmark as performance claim | PRESERVED — clearly labeled SYNTHETIC_TEST_ONLY |
| No qualification without independent evidence | PRESERVED — qualification_granted = false for all |
| Fail-closed scientific gates | PRESERVED — missing/unknown evidence holds, never passes |

---

## 11. Remaining Gaps (Owner-Blocked)

| Gap | Required action | Blocker |
|-----|----------------|---------|
| Calendar approval | Broker/session definition (open/close, holidays, DST) | Owner/external determination |
| Profile approval | Broker instrument specification (contract size, tick/pip, swap/rollover) | Owner/external determination |
| Legal approval | Provider license terms (HistData.com), redistribution rights | Owner/external determination |
| Scientific approval | Research protocol approval, data-quality review record | Owner/external determination |
| Continuous full-period accounting | Single-account compounded 22-month replay | Implementation (missing piece) |
| Real registered execution | Input-class gate widening | Owner authorization required |

---

## Bottom Line

All software-implementable historical-data and research-readiness safeguards are in place. The corpus is REAL_STRUCTURALLY_VALID with verified source-bound integrity. Zero instruments are research-eligible. Scientific qualification is NEVER claimed and remains pending until independent historical evidence is provided. External approvals (calendar, profile, legal, scientific) are owner-blocked and must not be invented.
