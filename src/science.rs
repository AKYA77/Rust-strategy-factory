//! Frozen chronological protocol execution. Executing evidence is distinct from qualification.
use crate::{
    Result,
    contracts::MAX_HOLD_MS,
    data::{self, Dataset},
    research::{self, Evaluation, Input},
    storage::{ExperimentKey, Registry, Stage},
    strategies::Strategy,
    tick_engine::{self, Costs},
    validation::{Fold, Interval, Observation},
};
use chrono::{Datelike, Months};
use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    pub training: Interval,
    pub folds: Vec<Fold>,
    pub holdout: Interval,
    pub candidates: Vec<Strategy>,
    pub costs: Costs,
    /// Preregistered total selection/testing budget; not an assertion of independent trials.
    pub trial_budget: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uncertainty_block_ms: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub robustness_policy: Option<crate::robustness::ProbePolicy>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub win_evidence_policy: Option<crate::win_evidence::Policy>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evidence_gate_policy: Option<crate::evidence_gates::Policy>,
}
impl Plan {
    pub fn canonical(&self) -> Result<Self> {
        if let Some(ms) = self.uncertainty_block_ms {
            crate::uncertainty::validate_block_ms(ms)?;
        }
        if let Some(policy) = &self.robustness_policy {
            policy.validate()?;
        }
        if let Some(policy) = &self.win_evidence_policy {
            policy.validate()?;
        }
        if let Some(policy) = &self.evidence_gate_policy {
            policy.validate()?;
            if self.win_evidence_policy.is_none()
                || self.robustness_policy.is_none()
                || self.folds.len() < policy.minimum_folds
                || self.robustness_policy.as_ref().is_some_and(|p| {
                    p.minimum_resolved_per_probe < policy.minimum_resolved_per_fold
                        || p.minimum_net_win_rate_bps < policy.minimum_net_win_rate_bps
                        || p.maximum_consecutive_losses > policy.maximum_consecutive_losses
                        || p.minimum_sum_net_micro_usd < policy.minimum_net_micro_usd
                })
            {
                return Err("evidence gates require frozen win/robustness policies and enough declared folds".into());
            }
        }
        self.training.validate()?;
        self.holdout.validate()?;
        if self.folds.is_empty()
            || self.folds.len() > 16
            || self.candidates.is_empty()
            || self.candidates.len() > 32
            || self.trial_budget < self.candidates.len() as u64
        {
            return Err("scientific plan exceeds or omits candidate/fold/trial budget".into());
        }
        let mut candidates = self
            .candidates
            .iter()
            .map(|s| Ok((s.identity()?, s.canonical()?)))
            .collect::<Result<Vec<_>>>()?;
        let required_trials = candidates.iter().try_fold(0u64, |n, (_, strategy)| {
            Ok::<_, String>(n + 1 + crate::robustness::cases(strategy, &self.costs)?.len() as u64)
        })?;
        if self.trial_budget < required_trials {
            return Err("trial budget omits frozen robustness cases".into());
        }
        candidates.sort_by(|a, b| a.0.cmp(&b.0));
        if candidates.windows(2).any(|w| w[0].0 == w[1].0) {
            return Err("duplicate frozen concept".into());
        }
        let mut end = self.training.end_exclusive_ms;
        let mut prior_train_end = self.training.end_exclusive_ms;
        for fold in &self.folds {
            fold.validate()?;
            if fold.train.end_exclusive_ms < prior_train_end
                || fold.train.start_ms != self.training.start_ms
                || fold.train.end_exclusive_ms < self.training.end_exclusive_ms
                || fold.test.start_ms < end
            {
                return Err("nonchronological or inconsistent prior-only folds".into());
            }
            let start = chrono::DateTime::from_timestamp_millis(fold.test.start_ms)
                .ok_or("invalid fold start")?;
            if start.day() != 1
                || start.time() != chrono::NaiveTime::MIN
                || start
                    .checked_add_months(Months::new(3))
                    .ok_or("fold calendar overflow")?
                    .timestamp_millis()
                    != fold.test.end_exclusive_ms
            {
                return Err(
                    "walk-forward tests must span three complete UTC calendar months".into(),
                );
            }
            prior_train_end = fold.train.end_exclusive_ms;
            end = fold.test.end_exclusive_ms;
        }
        if end
            .checked_add(MAX_HOLD_MS)
            .ok_or("holdout embargo overflow")?
            > self.holdout.start_ms
        {
            return Err("final holdout overlaps OOS or embargo".into());
        }
        Ok(Self {
            candidates: candidates.into_iter().map(|(_, s)| s).collect(),
            ..self.clone()
        })
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Evidence {
    pub phase: String,
    pub experiment_id: String,
    pub outcome: String,
    pub reused: bool,
}
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct DescriptiveStats {
    pub closed: usize,
    pub wins: usize,
    pub losses: usize,
    pub breakeven: usize,
    pub maximum_losing_streak: usize,
    pub sum_net_micro_usd: i128,
}
impl DescriptiveStats {
    pub(crate) fn calculate(observations: &[Observation]) -> Result<Self> {
        let mut stats = Self::default();
        let mut streak = 0;
        for observation in observations {
            stats.closed += 1;
            stats.sum_net_micro_usd = stats
                .sum_net_micro_usd
                .checked_add(observation.net_micro_usd)
                .ok_or("pooled P&L overflow")?;
            if observation.net_micro_usd > 0 {
                stats.wins += 1;
                streak = 0;
            } else if observation.net_micro_usd < 0 {
                stats.losses += 1;
                streak += 1;
            } else {
                stats.breakeven += 1;
            }
            stats.maximum_losing_streak = stats.maximum_losing_streak.max(streak);
        }
        Ok(stats)
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CandidateEvidence {
    pub concept_id: String,
    pub experiments: Vec<Evidence>,
    pub pooled_oos_reset_fold_stats: DescriptiveStats,
    pub unresolved_oos_positions: usize,
    pub failed_windows: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uncertainty: Option<crate::uncertainty::Diagnostic>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub block_uncertainty: Option<crate::uncertainty::BlockDiagnostic>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub robustness_assessment: Option<crate::robustness::ProbeAssessment>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub robustness: Vec<crate::robustness::EvidenceSet>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub breakdown: Option<crate::diagnostics::Breakdown>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub win_evidence: Option<crate::win_evidence::Diagnostic>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evidence_gate: Option<crate::evidence_gates::Assessment>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Report {
    pub protocol_id: String,
    pub dataset_hash: String,
    pub dataset_identity: String,
    pub compute_revision: String,
    pub status: String,
    pub data_class: data::DataClass,
    pub trial_budget: u64,
    pub candidates: Vec<CandidateEvidence>,
    pub missing_requirements: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProtocolResult {
    pub reused: bool,
    pub report: Report,
}
fn definition(plan: &Plan, input: &Input, revision: &str) -> Result<serde_json::Value> {
    let mut value = serde_json::json!({"version":"frozen-chronological-protocol-v7","neighborhood_method":crate::neighborhood::VERSION,"regime_method":crate::regimes::VERSION,"breakdown_method":crate::diagnostics::VERSION,"robustness_method":crate::robustness::VERSION,"robustness_cases":plan.candidates.iter().map(|s|crate::robustness::cases(s,&plan.costs)).collect::<Result<Vec<_>>>()?,"uncertainty_method":crate::uncertainty::VERSION,"plan":plan,"dataset_hash":input.manifest.content_hash,"dataset_identity":data::dataset_identity(&input.manifest)?,"profile_hash":input.manifest.profile_hash,"conversions_hash":data::hash(&input.conversions)?,"revision":revision,"engine":crate::ENGINE_VERSION,"indicators":crate::INDICATOR_VERSION,"signals":crate::SIGNAL_VERSION});
    if plan.evidence_gate_policy.is_some() {
        value["evidence_gate_method"] = crate::evidence_gates::VERSION.into();
    }
    if plan.win_evidence_policy.is_some() {
        value["win_evidence_method"] = crate::win_evidence::VERSION.into();
    }
    if plan.uncertainty_block_ms.is_some() {
        value["block_uncertainty_method"] = serde_json::json!(crate::uncertainty::BLOCK_VERSION);
    }
    if plan.robustness_policy.is_some() {
        value["robustness_assessment_method"] =
            serde_json::json!(crate::robustness::ASSESSMENT_VERSION);
    }
    Ok(value)
}

/// Exact presentation fields derived only from a hash-verified immutable report.
pub fn summary(report: &Report) -> Result<serde_json::Value> {
    let candidates=report.candidates.iter().map(|c|{let s=&c.pooled_oos_reset_fold_stats;serde_json::json!({"concept_id":c.concept_id,"closed":s.closed.to_string(),"wins":s.wins.to_string(),"losses":s.losses.to_string(),"breakevens":s.breakeven.to_string(),"maximum_losing_streak":s.maximum_losing_streak.to_string(),"reset_fold_net_micro_usd":s.sum_net_micro_usd.to_string(),"unresolved_oos_positions":c.unresolved_oos_positions.to_string(),"failed_windows":c.failed_windows.to_string(),"conditional_evidence":c.win_evidence.as_ref().map(|d|serde_json::json!({"method":d.method,"observations":d.observations.to_string(),"declared_trials":d.declared_trials.to_string(),"statistical_stake_basis_points":d.policy.stake_basis_points.to_string(),"family_error_basis_points":d.policy.family_error_basis_points.to_string(),"log_final_evidence":d.log_final_evidence.to_string(),"log_threshold":d.log_family_threshold.to_string(),"numerical_margin":d.numerical_margin.to_string(),"fixed_horizon_gate_passed":d.fixed_horizon_gate_passed,"warnings":d.warnings})),"robustness":c.robustness_assessment.as_ref().map(|a|serde_json::json!({"method":a.method,"state":a.state,"cases":a.cases.len().to_string(),"limitations":a.limitations})),"evidence_gate":c.evidence_gate.as_ref().map(|a|serde_json::json!({"method":a.method,"state":a.state,"criteria_passed":a.criteria_passed,"decisions":a.decisions,"remaining_blockers":a.remaining_blockers})),"qualification_granted":false})}).collect::<Vec<_>>();
    Ok(
        serde_json::json!({"protocol_id":report.protocol_id,"report_hash":data::hash(report)?,"compute_revision":report.compute_revision,"status":report.status,"declared_data_class":report.data_class,"declared_trials":report.trial_budget.to_string(),"candidates":candidates,"missing_requirements":report.missing_requirements,"qualification_granted":false,"scope":"Verified report presentation; descriptive/numerical evidence never replaces independent source, exposure, full-period and final qualification."}),
    )
}

/// Immutable report lookup verifies stored scientific evidence integrity.
pub fn read_report(registry: &Registry, id: &str) -> Result<Option<Report>> {
    let row:Option<(String,String)>=registry.connection.query_row("SELECT report_json,report_hash FROM scientific_protocols WHERE id=?1 AND report_json IS NOT NULL",[id],|r|Ok((r.get(0)?,r.get(1)?))).optional().map_err(|e|e.to_string())?;
    row.map(|(json, hash)| {
        let r: Report = serde_json::from_str(&json).map_err(|e| e.to_string())?;
        if r.protocol_id != id || data::hash(&r)? != hash {
            return Err("scientific report integrity mismatch".into());
        }
        Ok(r)
    })
    .transpose()
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Budget {
    pub feature_cells: usize,
    pub state_bytes: u64,
}
impl Default for Budget {
    fn default() -> Self {
        Self {
            feature_cells: 1_000_000,
            state_bytes: 256 * 1024 * 1024,
        }
    }
}
/// All definitions are frozen before any OOS or final evaluation. Retry reuses exact receipts.
pub fn execute(
    registry: &mut Registry,
    input: &mut Input,
    plan: &Plan,
    revision: &str,
    budget: &Budget,
) -> Result<ProtocolResult> {
    // Lazy-load dataset from paths if not yet in memory (CLI / direct-call path).
    // Writes back into input.dataset so all downstream borrows work.
    if input.dataset.is_none() {
        let paths = &input.dataset_paths;
        if paths.is_empty() {
            return Err("input dataset missing".into());
        }
        let mut concatenated: Option<Dataset> = None;
        let mut prev_last_ms: Option<i64> = None;
        let mut prev_last_seq: Option<u64> = None;
        for path in paths {
            let path_str = path.to_str().ok_or("non-UTF8 input path")?;
            let d: Dataset = if Path::new(path_str)
                .extension()
                .is_some_and(|e| e == "parquet")
            {
                crate::parquet_store::read(Path::new(path_str))
            } else if Path::new(path_str).extension().is_some_and(|e| e == "rsfb") {
                crate::blocked_native::read(Path::new(path_str), 2000000)
            } else if Path::new(path_str).extension().is_some_and(|e| e == "rsfz") {
                crate::compressed::read(Path::new(path_str))
            } else if Path::new(path_str).extension().is_some_and(|e| e == "rsf") {
                crate::native::read(Path::new(path_str))
            } else {
                let file = std::fs::File::open(path_str).map_err(|e| e.to_string())?;
                if file.metadata().map_err(|e| e.to_string())?.len() > 128 * 1024 * 1024 {
                    return Err("JSON exceeds 128 MiB input budget".into());
                }
                serde_json::from_reader(std::io::BufReader::new(file)).map_err(|e| e.to_string())
            }?;
            d.verify()?;
            let first_ms = d.manifest.first_ms;
            let last_ms = d.manifest.last_ms;
            let first_seq = d.ticks.first().map(|t| t.sequence);
            let last_seq = d.ticks.last().map(|t| t.sequence);
            if let Some(prev) = prev_last_ms
                && first_ms < prev
            {
                return Err("input chunks overlap".into());
            }
            prev_last_ms = Some(last_ms);
            if let Some(prev_seq) = prev_last_seq
                && first_seq.is_some_and(|s| s <= prev_seq)
            {
                return Err("input chunks not contiguous".into());
            }
            prev_last_seq = last_seq;
            match &mut concatenated {
                None => concatenated = Some(d),
                Some(acc) => {
                    acc.ticks.extend(d.ticks);
                    acc.manifest.last_ms = last_ms;
                    acc.manifest.events = acc
                        .manifest
                        .events
                        .checked_add(d.manifest.events)
                        .ok_or("event count overflow")?;
                }
            }
        }
        let mut dataset = concatenated.ok_or("input dataset missing")?;
        dataset.ticks.sort_by_key(|a| a.timestamp_ms);
        dataset.manifest.first_ms = dataset.ticks.first().map_or(0, |t| t.timestamp_ms);
        dataset.manifest.last_ms = dataset.ticks.last().map_or(0, |t| t.timestamp_ms);
        dataset.manifest.events = dataset.ticks.len();
        // Recompute aggregate content hash over all concatenated ticks so
        // Dataset::verify() validates the combined dataset, and so
        // input.manifest.content_hash matches the fully loaded dataset.
        dataset.manifest.content_hash = crate::data::hash(&dataset.ticks)?;
        input.manifest.content_hash = dataset.manifest.content_hash.clone();
        input.dataset = Some(dataset);
    }
    let d = input.dataset.as_ref().unwrap();
    d.verify()?;
    if input.manifest.class != data::DataClass::SyntheticTestOnly
        && input.manifest.class != data::DataClass::RealStructurallyValid
    {
        return Err("real protected-final execution blocked until independent qualification prerequisites are implemented".into());
    }
    if budget.feature_cells == 0 || budget.feature_cells > 4_000_000 {
        return Err("invalid protocol feature budget".into());
    }
    research::check_state_budget(registry, budget.state_bytes)?;
    let plan = plan.canonical()?;
    if input.conversions.len() != d.ticks.len() {
        return Err("event-aligned conversion coverage required".into());
    }
    for (tick, fx) in d.ticks.iter().zip(&input.conversions) {
        fx.validate(
            &d.profile,
            tick.timestamp_ms,
            plan.costs.max_conversion_age_ms,
        )?;
    }
    plan.costs.effective(&d.profile, d.ticks[0])?;
    let definition = definition(&plan, input, revision)?;
    let id = data::hash(&definition)?;
    let previous_definition: Option<String> = registry
        .connection
        .query_row(
            "SELECT definition_json FROM scientific_protocols WHERE id=?1",
            [&id],
            |r| r.get(0),
        )
        .optional()
        .map_err(|e| e.to_string())?;
    if let Some(previous) = &previous_definition
        && *previous != serde_json::to_string(&definition).map_err(|e| e.to_string())?
    {
        return Err("immutable scientific definition mismatch".into());
    }
    if let Some(report) = read_report(registry, &id)? {
        return Ok(ProtocolResult {
            reused: true,
            report,
        });
    }
    let ids = plan
        .candidates
        .iter()
        .map(|s| s.identity())
        .collect::<Result<Vec<_>>>()?;
    let mut allowed = Vec::new();
    for candidate in &plan.candidates {
        allowed.push((candidate.identity()?, data::hash(&plan.costs)?));
        for case in crate::robustness::cases(candidate, &plan.costs)? {
            allowed.push((case.strategy.identity()?, data::hash(&case.costs)?));
        }
    }
    // Prevent a retrospective OOS claim. Same-plan resumed tasks must match the frozen setup.
    {
        let mut q = registry
            .connection
            .prepare(
                "SELECT key_json FROM experiments WHERE json_extract(key_json,'$.instrument')=?1",
            )
            .map_err(|e| e.to_string())?;
        let rows = q
            .query_map(params![d.profile.symbol], |r| r.get::<_, String>(0))
            .map_err(|e| e.to_string())?;
        for row in rows {
            let key: ExperimentKey = serde_json::from_str(&row.map_err(|e| e.to_string())?)
                .map_err(|e| e.to_string())?;
            let exposed = plan
                .folds
                .iter()
                .map(|f| &f.test)
                .chain(std::iter::once(&plan.holdout))
                .any(|r| key.start_ms < r.end_exclusive_ms && key.end_exclusive_ms > r.start_ms);
            if exposed
                && (previous_definition.is_none()
                    || key.protocol_hash != id
                    || !allowed.contains(&(key.concept_hash.clone(), key.cost_hash.clone()))
                    || key.code_revision != revision
                    || key.profile_hash != input.manifest.profile_hash)
            {
                return Err(
                    "independent range already exposed outside this frozen protocol".into(),
                );
            }
        }
    }
    // Idempotent identical reservation also permits recovery after reservation-before-definition crash.
    registry.reserve_instrument_holdout(
        &input.manifest.content_hash,
        &d.profile.symbol,
        &plan.holdout,
        &id,
        &ids,
    )?;
    let json = serde_json::to_string(&definition).map_err(|e| e.to_string())?;
    {
        let _guard = crate::storage::writer_guard(&registry.connection)?;
        registry.connection.execute("INSERT OR IGNORE INTO scientific_protocols(id,definition_json,definition_hash) VALUES (?1,?2,?3)",params![id,json,data::hash(&definition)?]).map_err(|e|e.to_string())?;
    }
    let stored: String = registry
        .connection
        .query_row(
            "SELECT definition_json FROM scientific_protocols WHERE id=?1",
            [&id],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;
    if stored != json {
        return Err("immutable scientific definition mismatch".into());
    }
    registry.reserve_protocol_ranges(
        &input.manifest.content_hash,
        &d.profile.symbol,
        &id,
        &plan
            .folds
            .iter()
            .map(|f| f.test.clone())
            .collect::<Vec<_>>(),
    )?;
    let regimes = crate::regimes::Classifier::new(d)?;
    let mut candidates = Vec::new();
    for strategy in &plan.candidates {
        let mut experiments = Vec::new();
        let mut observations = Vec::new();
        let mut breakdown = crate::diagnostics::Breakdown::default();
        let mut unresolved = 0;
        let mut failed = 0;
        let mut windows = vec![(
            "selection-training".to_string(),
            plan.training.clone(),
            Stage::TickVerification,
            false,
        )];
        for (i, fold) in plan.folds.iter().enumerate() {
            windows.push((
                format!("fold-{i}-prior-training"),
                fold.train.clone(),
                Stage::TickVerification,
                false,
            ));
            windows.push((
                format!("fold-{i}-out-of-sample"),
                fold.test.clone(),
                Stage::TickVerification,
                true,
            ));
        }
        windows.push((
            "protected-final".into(),
            plan.holdout.clone(),
            Stage::IndependentValidation,
            false,
        ));
        let mut running_equity = crate::contracts::INITIAL_EQUITY;
        // Carried account state across consecutive OOS folds. Training and
        // selection windows always use None (isolated); only OOS folds read and
        // advance the carried state so the account remains one chronological
        // record across the research path.
        let mut running_continuity: Option<tick_engine::AccountContinuity> = None;
        for (phase, window, stage, is_oos) in windows {
            research::check_state_budget(registry, budget.state_bytes)?;
            // Training and selection windows are independent diagnostics that
            // always start from INITIAL_EQUITY. Only OOS folds chain equity
            // forward from the previous OOS fold's final marked equity.
            let fold_starting_equity = if is_oos {
                running_equity
            } else {
                crate::contracts::INITIAL_EQUITY
            };
            let result = research::evaluate_window(
                registry,
                input,
                strategy,
                &plan.costs,
                revision,
                budget.feature_cells,
                &Evaluation {
                    window,
                    stage,
                    protocol_hash: id.clone(),
                    starting_equity: fold_starting_equity,
                },
                fold_starting_equity,
                running_continuity.as_ref(),
            )?;
            if is_oos {
                // Fail-closed equity extraction: every evaluated OOS fold must
                // produce a valid final_marked_micro_usd. Missing tick_replay
                // (e.g. proof-rejected folds where no replay occurred) skips
                // equity chaining — running_equity stays unchanged, there is no
                // equity to carry forward from a rejected fold. A failed outcome
                // still aborts rather than carrying stale equity forward.
                if result.outcome == "failed" {
                    return Err("OOS replay failed; cannot carry forward invalid equity".into());
                }
                let tick_replay_opt = result.result.get("tick_replay").and_then(|v| v.as_object());
                if let Some(tick_replay) = tick_replay_opt {
                    let replay: tick_engine::Replay =
                        serde_json::from_value(serde_json::Value::Object(tick_replay.clone()))
                            .map_err(|e| format!("OOS replay deserialization failed: {e}"))?;
                    // Chain the REALIZED balance, not final_marked:
                    // final_marked includes unrealized P&L on open positions,
                    // and re-marking a carried position from its entry price
                    // would double-count that unrealized P&L.
                    running_equity = replay.realized_micro_usd;
                    running_continuity = Some(tick_engine::AccountContinuity {
                        position: replay.unresolved.clone(),
                        pending: replay.pending_entry.clone(),
                        peak: Some(replay.peak_micro_usd),
                        drawdown: Some(replay.maximum_drawdown_micro_usd),
                        entry_day: replay.entry_day,
                        consecutive_wins: replay.consecutive_wins,
                        consecutive_losses: replay.consecutive_losses,
                    });
                }
                // If tick_replay is missing/null (proof-rejected fold),
                // neither equity nor carried state is updated — no silent
                // fallback to a rejected fold's value.
            }
            if result.outcome == "failed" {
                failed += 1;
            }
            if is_oos {
                // Fold risk processing only applies when tick replay occurred.
                // Proof-rejected folds have tick_replay: null — skip entirely.
                let Some(tick_replay) =
                    result.result.get("tick_replay").and_then(|v| v.as_object())
                else {
                    // No tick replay — no trades, no fold risk to record.
                    experiments.push(Evidence {
                        phase,
                        experiment_id: result.experiment_id,
                        outcome: result.outcome,
                        reused: result.reused,
                    });
                    continue;
                };
                let mut fold = crate::diagnostics::FoldRisk::new(phase.clone());
                if let Some(trades) = tick_replay["trades"].as_array() {
                    if observations.len().saturating_add(trades.len()) > 1_000_000 {
                        return Err(
                            "protocol observation budget exceeded; committed evidence retained"
                                .into(),
                        );
                    }
                    fold.replay_present = true;
                    fold.unresolved = !tick_replay["unresolved"].is_null();
                    unresolved += usize::from(fold.unresolved);
                    for raw in trades {
                        let trade: crate::tick_engine::Trade =
                            serde_json::from_value(raw.clone()).map_err(|e| e.to_string())?;
                        breakdown.record(&trade, &mut fold)?;
                        breakdown.record_regime(
                            regimes.at(trade.entry_event, trade.entry_ms),
                            trade.net_micro_usd,
                        )?;
                        breakdown.record_momentum(
                            regimes.state(trade.entry_event, trade.entry_ms),
                            trade.net_micro_usd,
                        )?;
                        observations.push(Observation {
                            exit_ms: trade.exit_ms,
                            net_micro_usd: trade.net_micro_usd,
                        });
                    }
                }
                breakdown.folds.push(fold);
            }
            experiments.push(Evidence {
                phase,
                experiment_id: result.experiment_id,
                outcome: result.outcome,
                reused: result.reused,
            });
        }
        let robustness =
            crate::robustness::execute(registry, input, strategy, &plan, &id, revision, budget)?;
        let robustness_assessment = plan
            .robustness_policy
            .as_ref()
            .map(|policy| {
                crate::robustness::assess_probes(
                    strategy,
                    &plan.costs,
                    plan.folds.len(),
                    &robustness,
                    policy,
                )
            })
            .transpose()?;
        let mut candidate = CandidateEvidence {
            evidence_gate: None,
            win_evidence: plan
                .win_evidence_policy
                .as_ref()
                .map(|policy| {
                    crate::win_evidence::diagnose(&observations, plan.trial_budget, policy)
                })
                .transpose()?,
            concept_id: strategy.identity()?,
            experiments,
            pooled_oos_reset_fold_stats: DescriptiveStats::calculate(&observations)?,
            unresolved_oos_positions: unresolved,
            failed_windows: failed,
            breakdown: Some(breakdown),
            robustness,
            robustness_assessment,
            block_uncertainty: plan
                .uncertainty_block_ms
                .map(|ms| crate::uncertainty::diagnose_blocks(&observations, plan.trial_budget, ms))
                .transpose()?,
            uncertainty: Some(crate::uncertainty::diagnose(
                &observations,
                plan.trial_budget,
            )?),
        };
        if let Some(policy) = &plan.evidence_gate_policy {
            candidate.evidence_gate = Some(crate::evidence_gates::assess(
                &candidate,
                plan.folds.len(),
                plan.trial_budget,
                policy,
                plan.win_evidence_policy
                    .as_ref()
                    .ok_or("frozen win policy missing")?,
                plan.robustness_policy
                    .as_ref()
                    .ok_or("frozen probe policy missing")?,
            )?);
        }
        candidates.push(candidate);
    }
    // Numerical/descriptive execution alone cannot certify independent research qualification.
    let report=Report {protocol_id:id.clone(),dataset_hash:input.manifest.content_hash.clone(),dataset_identity:data::dataset_identity(&input.manifest)?,compute_revision:revision.into(),status:"INSUFFICIENT_EVIDENCE".into(),data_class:input.manifest.class,trial_budget:plan.trial_budget,candidates,
        missing_requirements:vec!["corpus-wide source-revision/alias exposure proof".into(),"approved full-history/profile/calendar evidence".into(),"dependence-aware uncertainty, regime validation and prespecified robustness acceptance gates".into(),"frozen full-period financial qualification and diversity ranking".into()]};
    let json = serde_json::to_string(&report).map_err(|e| e.to_string())?;
    if json.len() > 8 * 1024 * 1024 {
        return Err("scientific report exceeds metadata budget".into());
    }
    let n = {
        let _guard = crate::storage::writer_guard(&registry.connection)?;
        registry.connection.execute("UPDATE scientific_protocols SET report_json=?2,report_hash=?3 WHERE id=?1 AND report_json IS NULL",params![id,json,data::hash(&report)?]).map_err(|e|e.to_string())?
    };
    if n != 1 {
        let stored = read_report(registry, &id)?.ok_or("concurrent report publication failed")?;
        return Ok(ProtocolResult {
            reused: true,
            report: stored,
        });
    }
    Ok(ProtocolResult {
        reused: false,
        report,
    })
}
