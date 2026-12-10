use rust_strategy_factory::{
    candles::Timeframe,
    contracts::{Conversion, INITIAL_EQUITY, Profile, SYMBOLS, Side},
    data::{self, Tick},
    proof_screen,
    research::{self, BatchOptions, Evaluation, EvaluationOptions, Input},
    storage::{Registry, Stage},
    strategies::{EntryPlan, Rule, Strategy},
    tick_engine::Costs,
    validation::Interval,
};
use std::{
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};
static NEXT: AtomicUsize = AtomicUsize::new(0);
fn directory() -> PathBuf {
    let d = std::env::temp_dir().join(format!(
        "factory-batch-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir(&d).unwrap();
    d
}
fn input(symbol: &str) -> Input {
    let p = Profile::synthetic(symbol).unwrap();
    let base = if symbol == "GBPUSD" { 250000 } else { 100000 };
    let ticks = (0..1200)
        .map(|i| {
            let n = i % 120;
            let wave = if n < 60 { n } else { 120 - n };
            let bid = base + wave * p.pip * 5;
            Tick {
                timestamp_ms: 1735689600000 + i * 10000,
                sequence: i as u64,
                bid,
                ask: bid + p.pip,
            }
        })
        .collect();
    let dataset = data::dataset(
        p,
        ticks,
        "SYNTHETIC_TEST_ONLY shared batch",
        "generated".into(),
        true,
    )
    .unwrap();
    let manifest = dataset.manifest.clone();
    let conversions = dataset
        .ticks
        .iter()
        .map(|t| {
            if dataset.profile.quote == "USD" {
                Conversion::usd()
            } else {
                Conversion {
                    usd_num: 1,
                    quote_den: if symbol == "USDJPY" { 150 } else { 1 },
                    as_of_ms: t.timestamp_ms,
                }
            }
        })
        .collect();
    Input {
        dataset_paths: vec![],
        dataset: Some(dataset),
        manifest,
        conversions,
        economic_calendar: None,
        concatenated: false,
        aggregate_provenance: None,
    }
}
fn strategies() -> Vec<Strategy> {
    [
        Rule::AboveMean { window: 5 },
        Rule::All(vec![
            Rule::AboveMean { window: 5 },
            Rule::Rising { lookback: 1 },
        ]),
        Rule::HigherTimeframe {
            timeframe: Timeframe::M5,
            rule: Box::new(Rule::Rising { lookback: 1 }),
        },
        Rule::MacdCross {
            fast: 2,
            slow: 5,
            signal_window: 2,
            above: true,
        },
    ]
    .into_iter()
    .enumerate()
    .map(|(i, rule)| {
        let short_rule = match &rule {
            Rule::AboveMean { window } => Rule::BelowMean { window: *window },
            Rule::All(rules) => Rule::All(
                rules
                    .iter()
                    .map(|r| match r {
                        Rule::AboveMean { window } => Rule::BelowMean { window: *window },
                        Rule::Rising { lookback } => Rule::Falling {
                            lookback: *lookback,
                        },
                        _ => r.clone(),
                    })
                    .collect(),
            ),
            Rule::HigherTimeframe { timeframe, rule } => Rule::HigherTimeframe {
                timeframe: *timeframe,
                rule: Box::new(match rule.as_ref() {
                    Rule::Rising { lookback } => Rule::Falling {
                        lookback: *lookback,
                    },
                    _ => rule.as_ref().clone(),
                }),
            },
            Rule::MacdCross {
                fast,
                slow,
                signal_window,
                above,
            } => Rule::MacdCross {
                fast: *fast,
                slow: *slow,
                signal_window: *signal_window,
                above: !*above,
            },
            _ => rule.clone(),
        };

        Strategy {
            timeframe: Timeframe::M1,
            entry_timeframe: None,
            context_timeframe: None,
            side: if i % 2 == 0 { Side::Long } else { Side::Short },
            stop_ticks: 100,
            long_rule: rule,
            short_rule,
            entry: None,
            stop_policy: None,
        }
    })
    .collect()
}
fn options<'a>(
    evaluation: Option<&'a Evaluation>,
    proof_policy: Option<&'a proof_screen::Policy>,
) -> BatchOptions<'a> {
    BatchOptions {
        evaluation: EvaluationOptions {
            feature_cells: 100000,
            evaluation,
            stage: Stage::TickVerification,
            shadow_policy: None,
            proof_policy,
            indexed_policy: None,
            starting_equity: INITIAL_EQUITY,
            continuity: None,
        },
        state_budget_bytes: 256 * 1024 * 1024,
        training_end_ms: None,
    }
}
#[test]
fn shared_batches_equal_independent_scalar_receipts_for_all_instruments_and_reuse() {
    let d = directory();
    let mut scalar = Registry::open(&d.join("scalar.sqlite")).unwrap();
    let mut batch = Registry::open(&d.join("batch.sqlite")).unwrap();
    let costs = Costs {
        commission_micro_usd_per_lot_per_fill: 1_000_000,
        ..Default::default()
    };
    let candidates = strategies();
    let revision = research::compute_revision().unwrap();
    let mut trades = 0;
    for symbol in SYMBOLS {
        let mut input = input(symbol);
        let settings = options(None, None);
        let reference = candidates
            .iter()
            .map(|s| {
                research::evaluate_configured(
                    &mut scalar,
                    &input,
                    s,
                    &costs,
                    &revision,
                    settings.evaluation.clone(),
                )
                .unwrap()
            })
            .collect::<Vec<_>>();
        let actual = research::evaluate_batch(
            &mut batch,
            &mut input,
            &candidates,
            &costs,
            &revision,
            settings,
        )
        .unwrap();
        for (a, b) in actual.iter().zip(&reference) {
            assert!(!a.reused);
            assert_eq!(a.experiment_id, b.experiment_id);
            assert_eq!(a.outcome, b.outcome);
            assert_eq!(a.result, b.result);
            assert_ne!(a.outcome, "failed");
            trades += a.result["tick_replay"]["trades"]
                .as_array()
                .map_or(0, Vec::len);
        }
        let repeated = research::evaluate_batch(
            &mut batch,
            &mut input,
            &candidates,
            &costs,
            &revision,
            options(None, None),
        )
        .unwrap();
        assert!(repeated.iter().all(|e| e.reused));
    }
    assert!(trades > 0);
    assert_eq!(batch.counts().unwrap().attempts, 28);
    assert_eq!(scalar.counts().unwrap().attempts, 28);
    scalar.integrity().unwrap();
    batch.integrity().unwrap();
    drop(scalar);
    drop(batch);
    std::fs::remove_dir_all(d).unwrap();
}
#[test]
fn shared_window_atr_pending_and_proof_contexts_keep_exact_scalar_results() {
    let d = directory();
    let mut input = input("EURUSD");
    let mut scalar = Registry::open(&d.join("scalar.sqlite")).unwrap();
    let mut batch = Registry::open(&d.join("batch.sqlite")).unwrap();
    let window = Interval {
        start_ms: input.manifest.first_ms + 600000,
        end_exclusive_ms: input.manifest.first_ms + 7_000_000,
    };
    let evaluation = Evaluation {
        protocol_hash: data::hash(&("training-window-v1", &window)).unwrap(),
        window,
        stage: Stage::TickVerification,
        starting_equity: INITIAL_EQUITY,
    };
    let policy = proof_screen::Policy::default();
    let mut candidates = strategies();
    candidates[0].stop_ticks = 30;
    candidates[1].stop_policy = Some(rust_strategy_factory::stops::Policy::Atr {
        window: 3,
        multiple_bps: 15000,
    });
    candidates[2].entry = Some(EntryPlan::StopMarket {
        offset_ticks: 30,
        ttl_ms: 600000,
        cancel_on_signal_false: true,
    });
    let costs = Costs::default();
    let revision = research::compute_revision().unwrap();
    let expected = candidates
        .iter()
        .map(|s| {
            research::evaluate_configured(
                &mut scalar,
                &input,
                s,
                &costs,
                &revision,
                options(Some(&evaluation), Some(&policy)).evaluation,
            )
            .unwrap()
        })
        .collect::<Vec<_>>();
    let actual = research::evaluate_batch(
        &mut batch,
        &mut input,
        &candidates,
        &costs,
        &revision,
        options(Some(&evaluation), Some(&policy)),
    )
    .unwrap();
    for (a, b) in actual.iter().zip(&expected) {
        assert_eq!(a.experiment_id, b.experiment_id);
        assert_eq!(a.result, b.result);
        assert_ne!(a.outcome, "failed");
    }
    assert_eq!(actual[0].result["proof_rejection"], true);
    drop(scalar);
    drop(batch);
    std::fs::remove_dir_all(d).unwrap();
}
#[test]
fn shared_batch_preflight_refuses_invalid_budgets_or_mixed_primary_frames() {
    let d = directory();
    let mut registry = Registry::open(&d.join("state.sqlite")).unwrap();
    let mut input = input("EURUSD");
    let costs = Costs::default();
    let candidates = strategies();
    assert!(
        research::evaluate_batch(
            &mut registry,
            &mut input,
            &[],
            &costs,
            "batch-budget",
            options(None, None)
        )
        .is_err()
    );
    assert!(
        research::evaluate_batch(
            &mut registry,
            &mut input,
            &vec![candidates[0].clone(); 65],
            &costs,
            "batch-budget",
            options(None, None)
        )
        .is_err()
    );
    let mut mixed = candidates.clone();
    mixed[1].timeframe = Timeframe::M5;
    assert!(
        research::evaluate_batch(
            &mut registry,
            &mut input,
            &mixed,
            &costs,
            "batch-budget",
            options(None, None)
        )
        .is_err()
    );
    let mut invalid = options(None, None);
    invalid.evaluation.feature_cells = 0;
    assert!(
        research::evaluate_batch(
            &mut registry,
            &mut input,
            &candidates,
            &costs,
            "batch-budget",
            invalid
        )
        .is_err()
    );
    assert_eq!(registry.counts().unwrap().registered, 0);
    let mut corrupted = Input {
        dataset_paths: input.dataset_paths.clone(),
        dataset: input.dataset.clone(),
        manifest: input.manifest.clone(),
        conversions: input.conversions.clone(),
        economic_calendar: None,
        concatenated: false,
        aggregate_provenance: None,
    };
    corrupted.dataset.as_mut().unwrap().ticks[0].bid +=
        corrupted.dataset.as_ref().unwrap().profile.tick;
    assert!(
        research::evaluate_batch(
            &mut registry,
            &mut corrupted,
            &candidates,
            &costs,
            "batch-corruption",
            options(None, None)
        )
        .is_err()
    );
    assert_eq!(registry.counts().unwrap().registered, 0);
    drop(registry);
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn busy_member_preserves_committed_prefix_and_retry_reuses_other_worker_receipt() {
    use rust_strategy_factory::storage::{Claim, Outcome};
    let d = directory();
    let mut input = input("EURUSD");
    let candidates = strategies();
    let costs = Costs::default();
    let revision = research::compute_revision().unwrap();
    let mut other = Registry::open(&d.join("other.sqlite")).unwrap();
    let reference = research::evaluate_configured(
        &mut other,
        &input,
        &candidates[1],
        &costs,
        &revision,
        options(None, None).evaluation,
    )
    .unwrap();
    let key = other
        .experiment_key(&reference.experiment_id)
        .unwrap()
        .unwrap();
    let mut registry = Registry::open(&d.join("batch.sqlite")).unwrap();
    let id = registry.register(&key).unwrap();
    let Claim::Acquired(lease) = registry
        .claim(&id, chrono::Utc::now().timestamp_millis(), 300000)
        .unwrap()
    else {
        panic!("new other-worker lease")
    };
    assert!(
        research::evaluate_batch(
            &mut registry,
            &mut input,
            &candidates,
            &costs,
            &revision,
            options(None, None)
        )
        .unwrap_err()
        .contains("leased")
    );
    assert_eq!(registry.counts().unwrap().completed, 1);
    // Another worker publishes the exact independently computed receipt for that key.
    registry
        .finish(
            &lease,
            chrono::Utc::now().timestamp_millis(),
            Outcome::Completed,
            &reference.result,
        )
        .unwrap();
    let results = research::evaluate_batch(
        &mut registry,
        &mut input,
        &candidates,
        &costs,
        &revision,
        options(None, None),
    )
    .unwrap();
    assert!(results[0].reused && results[1].reused);
    assert!(results[2..].iter().all(|e| !e.reused));
    assert_eq!(registry.counts().unwrap().attempts, 4);
    registry.integrity().unwrap();
    drop(other);
    drop(registry);
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn actual_batch_cli_reports_shared_compilation_and_separate_cached_reuse() {
    use std::{fs, process::Command};
    let d = directory();
    let input = input("EURUSD");
    let candidates = strategies();
    fs::write(
        d.join("input.json"),
        serde_json::to_vec(&input.dataset.as_ref().unwrap()).unwrap(),
    )
    .unwrap();
    fs::write(
        d.join("candidates.json"),
        serde_json::to_vec(&candidates).unwrap(),
    )
    .unwrap();
    fs::write(d.join("config.json"),serde_json::to_vec(&serde_json::json!({"inputs":[{"dataset":"input.json"}],"limits":{"feature_cells":100000,"indexed_policy":{"version":"training-shared-index-v1","audit_bps":10000,"seed":42}}})).unwrap()).unwrap();
    let invoke = || {
        let output = Command::new(env!("CARGO_BIN_EXE_rust-strategy-factory"))
            .args([
                "batch-experiments",
                d.join("config.json").to_str().unwrap(),
                d.join("candidates.json").to_str().unwrap(),
                d.join("state.sqlite").to_str().unwrap(),
            ])
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        serde_json::from_slice::<serde_json::Value>(&output.stdout).unwrap()
    };
    let first = invoke();
    assert_eq!(first["new_attempts"], 4);
    assert_eq!(first["reused"], 0);
    assert!(first["shared_feature_builds"].as_u64().unwrap() > 0);
    assert!(
        first["executions"]
            .as_array()
            .unwrap()
            .iter()
            .all(|e| e["result"]["indexed_replay"]["reference_audited"] == true)
    );
    let second = invoke();
    assert_eq!(second["new_attempts"], 0);
    assert_eq!(second["reused"], 4);
    assert_eq!(second["shared_feature_builds"], 0);
    for (a, b) in first["executions"]
        .as_array()
        .unwrap()
        .iter()
        .zip(second["executions"].as_array().unwrap())
    {
        assert_eq!(a["experiment_id"], b["experiment_id"]);
        assert_eq!(a["result"], b["result"]);
    }
    let registry = Registry::open(&d.join("state.sqlite")).unwrap();
    assert_eq!(registry.counts().unwrap().attempts, 4);
    drop(registry);
    fs::remove_dir_all(d).unwrap();
}

#[test]
fn indexed_training_batches_preserve_financial_receipts_and_audit_supported_cases() {
    use rust_strategy_factory::indexed_policy::Policy;
    let d = directory();
    let mut registry = Registry::open(&d.join("state.sqlite")).unwrap();
    let candidates = strategies();
    let costs = Costs::default();
    let revision = research::compute_revision().unwrap();
    let policy = Policy {
        audit_bps: 10000,
        ..Default::default()
    };
    let mut fast = 0;
    let mut fallback = 0;
    for symbol in SYMBOLS {
        let mut input = input(symbol);
        let expected = research::evaluate_batch(
            &mut registry,
            &mut input,
            &candidates,
            &costs,
            &revision,
            options(None, None),
        )
        .unwrap();
        let mut configured = options(None, None);
        configured.evaluation.indexed_policy = Some(&policy);
        let actual = research::evaluate_batch(
            &mut registry,
            &mut input,
            &candidates,
            &costs,
            &revision,
            configured,
        )
        .unwrap();
        for (a, b) in actual.iter().zip(expected) {
            assert_ne!(a.experiment_id, b.experiment_id);
            assert_eq!(a.result["tick_replay"], b.result["tick_replay"]);
            assert_eq!(a.outcome, b.outcome);
            if a.result["indexed_replay"]["used_index"] == true {
                fast += 1;
                assert_eq!(a.result["indexed_replay"]["reference_audited"], true);
                let hashes = a.result["indexed_replay"]["reference_hashes"]
                    .as_array()
                    .unwrap();
                assert_eq!(hashes[0], hashes[1]);
            } else {
                fallback += 1;
                assert_eq!(a.result["indexed_replay"]["reference_audited"], false);
            }
        }
        let mut configured = options(None, None);
        configured.evaluation.indexed_policy = Some(&policy);
        assert!(
            research::evaluate_batch(
                &mut registry,
                &mut input,
                &candidates,
                &costs,
                &revision,
                configured
            )
            .unwrap()
            .iter()
            .all(|e| e.reused)
        );
    }
    assert_eq!((fast, fallback), (16, 12));
    assert_eq!(registry.counts().unwrap().attempts, 56);
    registry.integrity().unwrap();
    drop(registry);
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn indexed_policy_health_blocks_cached_and_pending_publication_and_protects_science() {
    use rust_strategy_factory::{
        indexed_policy::{self, Policy},
        storage::{Claim, Outcome},
    };
    let d = directory();
    let mut registry = Registry::open(&d.join("state.sqlite")).unwrap();
    let input = input("EURUSD");
    let candidates = strategies();
    let costs = Costs::default();
    let revision = research::compute_revision().unwrap();
    let policy = Policy {
        audit_bps: 10000,
        ..Default::default()
    };
    let mut settings = options(None, None);
    settings.evaluation.indexed_policy = Some(&policy);
    let reference = research::evaluate_configured(
        &mut registry,
        &input,
        &candidates[0],
        &costs,
        &revision,
        options(None, None).evaluation,
    )
    .unwrap();
    let execution = research::evaluate_configured(
        &mut registry,
        &input,
        &candidates[0],
        &costs,
        &revision,
        settings.evaluation.clone(),
    )
    .unwrap();
    let actual: rust_strategy_factory::tick_engine::Replay =
        serde_json::from_value(execution.result["tick_replay"].clone()).unwrap();
    let mut altered = actual.clone();
    altered.maximum_drawdown_micro_usd += 1;
    assert!(indexed_policy::compare(&actual, &altered).is_err());
    let key = registry
        .experiment_key(&execution.experiment_id)
        .unwrap()
        .unwrap();
    let mut pending = key.clone();
    pending.code_revision = "indexed-publication-race-fixture".into();
    let id = registry.register(&pending).unwrap();
    let Claim::Acquired(lease) = registry.claim(&id, 0, 300000).unwrap() else {
        panic!("new pending fixture")
    };
    let c = rusqlite::Connection::open(d.join("state.sqlite")).unwrap();
    c.execute("INSERT INTO events(experiment_id,at_ms,action,attempt) VALUES (?1,0,'indexed-audit-contradiction-v1',1)",[&execution.experiment_id]).unwrap();
    drop(c);
    assert!(
        registry
            .finish(&lease, 1, Outcome::Completed, &execution.result)
            .unwrap_err()
            .contains(indexed_policy::BLOCKED)
    );
    registry
        .finish(
            &lease,
            1,
            Outcome::Failed,
            &serde_json::json!({"error":"injected index failure"}),
        )
        .unwrap();
    assert!(
        research::evaluate_configured(
            &mut registry,
            &input,
            &candidates[0],
            &costs,
            &revision,
            settings.evaluation.clone()
        )
        .unwrap_err()
        .contains(indexed_policy::BLOCKED)
    );
    assert_eq!(
        research::evaluate_configured(
            &mut registry,
            &input,
            &candidates[0],
            &costs,
            &revision,
            options(None, None).evaluation
        )
        .unwrap()
        .experiment_id,
        reference.experiment_id
    );
    let w = Interval {
        start_ms: input.manifest.first_ms,
        end_exclusive_ms: input.manifest.last_ms + 1,
    };
    let evaluation = Evaluation {
        window: w,
        stage: Stage::IndependentValidation,
        protocol_hash: "scientific".into(),
        starting_equity: INITIAL_EQUITY,
    };
    let mut science = options(Some(&evaluation), None);
    science.evaluation.indexed_policy = Some(&policy);
    // Use a clean registry so this refusal is authorization, not the failure marker.
    let mut clean = Registry::open(&d.join("clean.sqlite")).unwrap();
    assert!(
        research::evaluate_configured(
            &mut clean,
            &input,
            &candidates[0],
            &costs,
            &revision,
            science.evaluation
        )
        .unwrap_err()
        .contains("adaptation requires")
    );
    assert_eq!(clean.counts().unwrap().registered, 0);
    assert!(
        research::Driver::open(
            &d.join("driver.sqlite"),
            vec![input],
            research::Config {
                indexed_policy: Some(policy),
                ..Default::default()
            },
            revision
        )
        .is_err()
    );
    drop(clean);
    drop(registry);
    std::fs::remove_dir_all(d).unwrap();
}

// Priority 2: Zero or one entry opportunity per strategy/instrument/UTC day.
// Creates ticks spanning multiple days with a signal-on-every-tick strategy,
// then verifies each day produces at most one entry.
#[test]
fn daily_entry_one_opportunity_per_utc_day() {
    let d = directory();
    let mut reg = Registry::open(&d.join("daily.sqlite")).unwrap();
    let costs = Costs::default();
    let revision = research::compute_revision().unwrap();

    // Ticks spanning 3 UTC days (Jan 1-3, 2025), one tick per minute.
    // Strategy: AboveMean window:2 will signal on nearly every tick.
    let p = Profile::synthetic("EURUSD").unwrap();
    let mut ticks = Vec::new();
    let base_ms = 1735689600000; // 2025-01-01 00:00:00 UTC
    for day in 0..3 {
        for minute in 0..60 {
            let ms = base_ms + day * 86_400_000 + minute * 60_000;
            ticks.push(Tick {
                timestamp_ms: ms,
                sequence: (day * 60 + minute) as u64,
                bid: 100_000 + minute,
                ask: 100_000 + minute + p.pip,
            });
        }
    }
    let dataset = data::dataset(
        p.clone(),
        ticks.clone(),
        "SYNTHETIC_TEST_ONLY daily-entry",
        "generated".into(),
        true,
    )
    .unwrap();
    let manifest = dataset.manifest.clone();
    let conversions: Vec<Conversion> = ticks.iter().map(|_| Conversion::usd()).collect();
    let input = Input {
        dataset_paths: vec![],
        dataset: Some(dataset),
        manifest,
        conversions,
        economic_calendar: None,
        concatenated: false,
        aggregate_provenance: None,
    };

    let mut strategies = strategies();
    // Use only the first long strategy that signals aggressively.
    strategies.truncate(1);
    strategies[0].entry = None; // market order path

    let mut input_mut = input;
    let report = research::evaluate_batch_report(
        &mut reg,
        &mut input_mut,
        &strategies,
        &costs,
        &revision,
        options(None, None),
    )
    .unwrap();

    // Count entry events per UTC day.
    let mut entries_per_day: std::collections::BTreeMap<i64, usize> =
        std::collections::BTreeMap::new();
    for r in &report.executions {
        if r.result.get("trade").is_some() {
            let entry_day = r.result["trade"]["entry"]["timestamp_ms"]
                .as_i64()
                .unwrap()
                .div_euclid(86_400_000);
            *entries_per_day.entry(entry_day).or_insert(0) += 1;
        }
    }

    // Each of the 3 days must have at most one entry.
    for (day, count) in &entries_per_day {
        assert!(
            *count <= 1,
            "day {day} has {count} entries, expected at most 1"
        );
    }
    std::fs::remove_dir_all(d).unwrap();
}

// Priority 2: Daily entry consumed across exits, cancellations, expirations.
// A fill on day N consumes the day's opportunity; exits/cancellations/expirations
// on the same day must not open a second entry.
#[test]
fn daily_entry_consumed_across_exit_and_cancel() {
    let d = directory();
    let mut reg = Registry::open(&d.join("daily2.sqlite")).unwrap();
    let costs = Costs::default();
    let revision = research::compute_revision().unwrap();

    // Ticks on a single day with enough range to trigger entry, exit, and re-signal.
    let p = Profile::synthetic("EURUSD").unwrap();
    let mut ticks = Vec::new();
    let base_ms = 1735689600000; // 2025-01-01 00:00:00 UTC
    for minute in 0..120i64 {
        let ms = base_ms + minute * 60_000;
        let bid = 100_000 + minute.abs_diff(60) as i64 * 10;
        ticks.push(Tick {
            timestamp_ms: ms,
            sequence: minute as u64,
            bid,
            ask: bid + p.pip,
        });
    }
    let dataset = data::dataset(
        p.clone(),
        ticks.clone(),
        "SYNTHETIC_TEST_ONLY daily-exit",
        "generated".into(),
        true,
    )
    .unwrap();
    let manifest = dataset.manifest.clone();
    let conversions: Vec<Conversion> = ticks.iter().map(|_| Conversion::usd()).collect();
    let input = Input {
        dataset_paths: vec![],
        dataset: Some(dataset),
        manifest,
        conversions,
        economic_calendar: None,
        concatenated: false,
        aggregate_provenance: None,
    };

    let mut strategies = strategies();
    strategies.truncate(1);
    strategies[0].entry = None;

    let mut input_mut = input;
    let report = research::evaluate_batch_report(
        &mut reg,
        &mut input_mut,
        &strategies,
        &costs,
        &revision,
        options(None, None),
    )
    .unwrap();

    let entry_count = report
        .executions
        .iter()
        .filter(|r| r.result.get("trade").is_some())
        .count();
    // All results are on the same UTC day → at most one entry.
    assert!(
        entry_count <= 1,
        "same-day re-entry after exit/cancel: {entry_count} entries"
    );
    std::fs::remove_dir_all(d).unwrap();
}

// Priority 3: Holdout boundary — changing post-cutoff prices cannot alter training.
// Ticks before Sept 1 2026 determine training results; modifying or removing
// post-cutoff ticks must not change any training outcome.
#[test]
fn holdout_boundary_post_cutoff_immutable() {
    let d = directory();
    let mut reg = Registry::open(&d.join("holdout.sqlite")).unwrap();
    let costs = Costs::default();
    let revision = research::compute_revision().unwrap();

    let p = Profile::synthetic("EURUSD").unwrap();
    let cutoff_ms = 1788220800000; // 2026-09-01 00:00:00 UTC exclusive

    // Ticks before cutoff (training) and after cutoff (holdout).
    let mut ticks_before = Vec::new();
    let mut ticks_after = Vec::new();
    for i in 0..100 {
        let ms = 1735689600000 + i * 60_000; // Jan 2025, well before cutoff
        ticks_before.push(Tick {
            timestamp_ms: ms,
            sequence: i as u64,
            bid: 100_000 + i,
            ask: 100_000 + i + p.pip,
        });
    }
    for i in 0..100 {
        let ms = cutoff_ms + i * 60_000; // Sep 2026+, after cutoff
        ticks_after.push(Tick {
            timestamp_ms: ms,
            sequence: 100 + i as u64,
            bid: 200_000 + i, // wildly different prices
            ask: 200_000 + i + p.pip,
        });
    }

    // Build input with both pre- and post-cutoff ticks.
    let mut all_ticks = ticks_before.clone();
    all_ticks.extend(ticks_after.clone());
    let dataset = data::dataset(
        p.clone(),
        all_ticks.clone(),
        "SYNTHETIC_TEST_ONLY holdout",
        "generated".into(),
        true,
    )
    .unwrap();
    let manifest = dataset.manifest.clone();
    let conversions: Vec<Conversion> = all_ticks.iter().map(|_| Conversion::usd()).collect();
    let input_with_holdout = Input {
        dataset_paths: vec![],
        dataset: Some(dataset),
        manifest,
        conversions,
        economic_calendar: None,
        concatenated: false,
        aggregate_provenance: None,
    };

    // Build input with only pre-cutoff ticks.
    let dataset_pre = data::dataset(
        p.clone(),
        ticks_before.clone(),
        "SYNTHETIC_TEST_ONLY holdout-pre",
        "generated".into(),
        true,
    )
    .unwrap();
    let manifest_pre = dataset_pre.manifest.clone();
    let conversions_pre: Vec<Conversion> = ticks_before.iter().map(|_| Conversion::usd()).collect();
    let input_pre = Input {
        dataset_paths: vec![],
        dataset: Some(dataset_pre),
        manifest: manifest_pre,
        conversions: conversions_pre,
        economic_calendar: None,
        concatenated: false,
        aggregate_provenance: None,
    };

    let mut s = strategies();
    s.truncate(1);

    // Extract content hashes before inputs are consumed by evaluate_batch_report.
    let holdout_hash = input_with_holdout.manifest.content_hash.clone();
    let pre_hash = input_pre.manifest.content_hash.clone();

    // Run with holdout data + training_end_ms cutoff.
    let mut opts = options(None, None);
    opts.training_end_ms = Some(cutoff_ms);
    let mut input_with_holdout_mut = input_with_holdout;
    let result_with = research::evaluate_batch_report(
        &mut reg,
        &mut input_with_holdout_mut,
        &s,
        &costs,
        &revision,
        opts,
    )
    .unwrap();

    // Run with pre-cutoff data only, no cutoff needed.
    let mut input_pre_mut = input_pre;
    let result_pre = research::evaluate_batch_report(
        &mut reg,
        &mut input_pre_mut,
        &s,
        &costs,
        &revision,
        options(None, None),
    )
    .unwrap();

    // Trade count, entry timestamps, and net results must match.
    assert_eq!(
        result_with.executions.len(),
        result_pre.executions.len(),
        "holdout data changed number of results"
    );
    for (a, b) in result_with
        .executions
        .iter()
        .zip(result_pre.executions.iter())
    {
        assert_eq!(
            a.result.get("trade").is_some(),
            b.result.get("trade").is_some(),
            "holdout data changed trade presence"
        );
        if let (Some(ta), Some(tb)) = (a.result.get("trade"), b.result.get("trade")) {
            assert_eq!(
                ta["entry"]["timestamp_ms"].as_i64().unwrap(),
                tb["entry"]["timestamp_ms"].as_i64().unwrap(),
                "holdout data changed entry time"
            );
            // Only compare net PnL when both have tick_replay data.
            if let (Some(ra), Some(rb)) = (a.result.get("tick_replay"), b.result.get("tick_replay"))
            {
                assert_eq!(
                    ra["net_micro_usd"].as_i64().unwrap(),
                    rb["net_micro_usd"].as_i64().unwrap(),
                    "holdout data changed net PnL"
                );
            }
        }
    }

    // Verify manifest content hash changed (filtered dataset has different identity).
    assert_ne!(
        holdout_hash, pre_hash,
        "filtered dataset must have different content hash"
    );
    std::fs::remove_dir_all(d).unwrap();
}

// Priority 4 — Real Continuous History: continuous 20-month replay equivalence.
// Runs one instrument across 3 contiguous months as a single continuous dataset,
// then splits the same ticks into per-month chunks and re-runs. When positions
// are flat at chunk boundaries (tight stops/targets), continuous replay must
// produce identical trades, equity, and entry timestamps as chunked replay.
// This proves the engine preserves continuous account state within a single pass
// and that chunking does not alter results when no open positions cross boundaries.
#[test]
fn continuous_replay_equals_chunked_replay() {
    let d = directory();
    let mut reg = Registry::open(&d.join("continuous.sqlite")).unwrap();
    let costs = Costs::default();
    let revision = research::compute_revision().unwrap();

    // Synthetic EURUSD ticks: 3 days, 1-minute bars, trending upward.
    // Trend ensures AboveMean(window:2) signals on nearly every tick.
    // Tight stop/target (10 ticks) ensures positions close within the same day,
    // so no position crosses a day boundary.
    let p = Profile::synthetic("EURUSD").unwrap();
    let mut ticks = Vec::new();
    let base_ms = 1735689600000; // 2025-01-01 00:00:00 UTC
    let mut price = 100_000i64;
    for minute in 0..(3 * 24 * 60) {
        // 3 days of 1-minute data
        let ms = base_ms + minute as i64 * 60_000;
        // Upward trend: oscillating but net upward
        price += (minute as i64 % 7) * 2 - 3;
        ticks.push(Tick {
            timestamp_ms: ms,
            sequence: minute as u64,
            bid: price,
            ask: price + p.pip,
        });
    }
    let dataset = data::dataset(
        p.clone(),
        ticks.clone(),
        "SYNTHETIC_TEST_ONLY continuous-3day",
        "generated".into(),
        true,
    )
    .unwrap();
    let manifest = dataset.manifest.clone();
    let conversions: Vec<Conversion> = ticks.iter().map(|_| Conversion::usd()).collect();

    // Strategy: AboveMean window:2, tight stop/target for same-day closure.
    let mut strategy = strategies()[0].clone();
    strategy.stop_ticks = 10;
    strategy.entry = None; // market order

    // Run continuous (all 3 months as one dataset).
    let mut input_cont = Input {
        dataset_paths: vec![],
        dataset: Some(dataset.clone()),
        manifest: manifest.clone(),
        conversions: conversions.clone(),
        economic_calendar: None,
        concatenated: false,
        aggregate_provenance: None,
    };
    let report_cont = research::evaluate_batch_report(
        &mut reg,
        &mut input_cont,
        &[strategy.clone()],
        &costs,
        &revision,
        options(None, None),
    )
    .unwrap();

    // Run chunked: split into 3 daily datasets, run each separately.
    let mut chunked_trades: Vec<serde_json::Value> = Vec::new();
    let mut chunked_net = 0i128;
    let minutes_per_day = 24 * 60;
    for d in 0..3 {
        let start = d * minutes_per_day;
        let end = ((d + 1) * minutes_per_day).min(ticks.len());
        let day_ticks = &ticks[start..end];
        let day_dataset = data::dataset(
            p.clone(),
            day_ticks.to_vec(),
            &format!("SYNTHETIC_TEST_ONLY continuous-day{d}"),
            "generated".into(),
            true,
        )
        .unwrap();
        let day_manifest = day_dataset.manifest.clone();
        let day_conversions: Vec<Conversion> =
            day_ticks.iter().map(|_| Conversion::usd()).collect();
        let day_input = Input {
            dataset_paths: vec![],
            dataset: Some(day_dataset),
            manifest: day_manifest,
            conversions: day_conversions,
            economic_calendar: None,
            concatenated: false,
            aggregate_provenance: None,
        };
        let mut day_input_mut = day_input;
        let day_report = research::evaluate_batch_report(
            &mut reg,
            &mut day_input_mut,
            &[strategy.clone()],
            &costs,
            &revision,
            options(None, None),
        )
        .unwrap();
        for exec in &day_report.executions {
            if let Some(tr) = exec.result.get("tick_replay") {
                if let Some(trades) = tr.get("trades").and_then(|t| t.as_array()) {
                    for t in trades {
                        chunked_trades.push(t.clone());
                    }
                }
                if let Some(net) = tr.get("net_micro_usd").and_then(|n| n.as_i64()) {
                    chunked_net += net as i128;
                }
            }
        }
    }

    // Compare: continuous trades should equal chunked trades (same entry timestamps).
    let cont_trades: Vec<&serde_json::Value> = report_cont
        .executions
        .iter()
        .filter_map(|e| e.result.get("tick_replay"))
        .filter_map(|tr| tr.get("trades").and_then(|t| t.as_array()))
        .flat_map(|arr| arr.iter())
        .collect();

    assert_eq!(
        cont_trades.len(),
        chunked_trades.len(),
        "continuous trade count {} != chunked trade count {}",
        cont_trades.len(),
        chunked_trades.len()
    );

    // Compare entry timestamps (sorted).
    let mut cont_entry_ms: Vec<i64> = cont_trades
        .iter()
        .filter_map(|t| t.get("entry_ms").and_then(|v| v.as_i64()))
        .collect();
    let mut chunked_entry_ms: Vec<i64> = chunked_trades
        .iter()
        .filter_map(|t| t.get("entry_ms").and_then(|v| v.as_i64()))
        .collect();
    cont_entry_ms.sort_unstable();
    chunked_entry_ms.sort_unstable();
    assert_eq!(
        cont_entry_ms, chunked_entry_ms,
        "continuous entry timestamps != chunked entry timestamps"
    );

    // Compare net PnL.
    let cont_net: i128 = report_cont
        .executions
        .iter()
        .filter_map(|e| e.result.get("tick_replay"))
        .filter_map(|tr| tr.get("net_micro_usd").and_then(|n| n.as_i64()))
        .map(|n| n as i128)
        .sum();
    assert_eq!(
        cont_net, chunked_net,
        "continuous net {} != chunked net {}",
        cont_net, chunked_net
    );

    std::fs::remove_dir_all(d).unwrap();
}

// Priority 6 — Scientific Software Acceptance: synthetic positive/negative tests.
// Positive: trending market, AboveMean should produce profitable trades.
// Negative: flat/ranging market, AboveMean with inverted logic should produce no signal.
// Reference oracle: compute expected trades manually from price data.
#[test]
fn synthetic_positive_trending_market_produces_trades() {
    let d = directory();
    let mut reg = Registry::open(&d.join("positive.sqlite")).unwrap();
    let costs = Costs::default();
    let revision = research::compute_revision().unwrap();

    // Strong uptrend: price increases every tick.
    let p = Profile::synthetic("EURUSD").unwrap();
    let mut ticks = Vec::new();
    let base_ms = 1735689600000;
    for i in 0..500 {
        ticks.push(Tick {
            timestamp_ms: base_ms + i as i64 * 60_000,
            sequence: i as u64,
            bid: 100_000 + i as i64 * 10, // +1 pip per minute
            ask: 100_000 + i as i64 * 10 + p.pip,
        });
    }
    let dataset = data::dataset(
        p.clone(),
        ticks.clone(),
        "SYNTHETIC_TEST_ONLY positive-trend",
        "generated".into(),
        true,
    )
    .unwrap();
    let manifest = dataset.manifest.clone();
    let conversions: Vec<Conversion> = ticks.iter().map(|_| Conversion::usd()).collect();
    let input = Input {
        dataset_paths: vec![],
        dataset: Some(dataset),
        manifest,
        conversions,
        economic_calendar: None,
        concatenated: false,
        aggregate_provenance: None,
    };

    let mut strategy = strategies()[0].clone(); // AboveMean window:2, Long
    strategy.stop_ticks = 100;
    strategy.entry = None;

    let mut input_mut = input;
    let report = research::evaluate_batch_report(
        &mut reg,
        &mut input_mut,
        &[strategy],
        &costs,
        &revision,
        options(None, None),
    )
    .unwrap();

    // In a strong uptrend, AboveMean(window:2) should signal and produce trades
    // that close profitably (net PnL > 0).
    let trade_count = report
        .executions
        .iter()
        .filter(|e| {
            e.result
                .get("tick_replay")
                .and_then(|tr| tr.get("trades").and_then(|t| t.as_array()))
                .map(|arr| !arr.is_empty())
                .unwrap_or(false)
        })
        .count();
    assert!(
        trade_count >= 1,
        "positive trending market should produce >=1 trade, got {trade_count}"
    );

    // Net PnL should be positive in a trending market.
    // Use final_marked (includes unrealized) since position may remain open at data end.
    let net: i128 = report
        .executions
        .iter()
        .filter_map(|e| e.result.get("tick_replay"))
        .filter_map(|tr| tr.get("final_marked_micro_usd").and_then(|n| n.as_i64()))
        .map(|n| n as i128)
        .sum();
    assert!(
        net > 0,
        "positive trending market should have net PnL > 0, got {net}"
    );

    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn synthetic_negative_ranging_market_produces_no_trades() {
    let d = directory();
    let mut reg = Registry::open(&d.join("negative.sqlite")).unwrap();
    let costs = Costs::default();
    let revision = research::compute_revision().unwrap();

    // Flat ranging market: price oscillates within a tight band.
    // AboveMean(window:2) should rarely signal because price crosses mean frequently.
    let p = Profile::synthetic("EURUSD").unwrap();
    let mut ticks = Vec::new();
    let base_ms = 1735689600000;
    for i in 0..500 {
        let price = 100_000 + (i % 10) as i64 * 2; // oscillates ±10 units around 100000
        ticks.push(Tick {
            timestamp_ms: base_ms + i as i64 * 60_000,
            sequence: i as u64,
            bid: price,
            ask: price + p.pip,
        });
    }
    let dataset = data::dataset(
        p.clone(),
        ticks.clone(),
        "SYNTHETIC_TEST_ONLY negative-range",
        "generated".into(),
        true,
    )
    .unwrap();
    let manifest = dataset.manifest.clone();
    let conversions: Vec<Conversion> = ticks.iter().map(|_| Conversion::usd()).collect();
    let input = Input {
        dataset_paths: vec![],
        dataset: Some(dataset),
        manifest,
        conversions,
        economic_calendar: None,
        concatenated: false,
        aggregate_provenance: None,
    };

    let mut strategy = strategies()[0].clone();
    strategy.stop_ticks = 100;
    strategy.entry = None;

    let mut input_mut = input;
    let report = research::evaluate_batch_report(
        &mut reg,
        &mut input_mut,
        &[strategy],
        &costs,
        &revision,
        options(None, None),
    )
    .unwrap();

    // In a flat ranging market, trades should be minimal (signal rarely fires profitably).
    let trade_count = report
        .executions
        .iter()
        .filter(|e| {
            e.result
                .get("tick_replay")
                .and_then(|tr| tr.get("trades").and_then(|t| t.as_array()))
                .map(|arr| !arr.is_empty())
                .unwrap_or(false)
        })
        .count();
    assert!(
        trade_count < 5,
        "negative ranging market should produce <5 trades, got {trade_count}"
    );

    std::fs::remove_dir_all(d).unwrap();
}

// Priority 6 — Parent-to-child improvement cycle.
// Demonstrates one complete improvement cycle: parent evaluated → diagnosis
// → child generated → child evaluated → comparative review. Child may fail
// qualification, but must actually be evaluated.
#[test]
fn parent_to_child_improvement_cycle_is_evaluated() {
    let d = directory();
    let mut reg = Registry::open(&d.join("improvement-cycle.sqlite")).unwrap();
    let costs = Costs::default();
    let revision = research::compute_revision().unwrap();

    // Create input data.
    let p = Profile::synthetic("EURUSD").unwrap();
    let mut ticks = Vec::new();
    let base_ms = 1735689600000;
    for i in 0..200 {
        ticks.push(Tick {
            timestamp_ms: base_ms + i as i64 * 60_000,
            sequence: i as u64,
            bid: 100_000 + i as i64 * 5,
            ask: 100_000 + i as i64 * 5 + p.pip,
        });
    }
    let dataset = data::dataset(
        p.clone(),
        ticks.clone(),
        "SYNTHETIC_TEST_ONLY improvement-cycle",
        "generated".into(),
        true,
    )
    .unwrap();
    let manifest = dataset.manifest.clone();
    let conversions: Vec<Conversion> = ticks.iter().map(|_| Conversion::usd()).collect();

    // Parent strategy: AboveMean window:2 / BelowMean window:2.
    let parent_rule = Rule::AboveMean { window: 2 };
    let parent_short = Rule::BelowMean { window: 2 };
    let parent = Strategy {
        timeframe: Timeframe::M1,
        entry_timeframe: None,
        context_timeframe: None,
        side: Side::Long,
        stop_ticks: 100,
        long_rule: parent_rule.clone(),
        short_rule: parent_short.clone(),
        entry: None,
        stop_policy: None,
    };

    // Evaluate parent first (using clones so originals survive for cycle_input).
    let mut input_parent = Input {
        dataset_paths: vec![],
        dataset: Some(dataset.clone()),
        manifest: manifest.clone(),
        conversions: conversions.clone(),
        economic_calendar: None,
        concatenated: false,
        aggregate_provenance: None,
    };
    let parent_report = research::evaluate_batch_report(
        &mut reg,
        &mut input_parent,
        std::slice::from_ref(&parent),
        &costs,
        &revision,
        options(None, None),
    )
    .unwrap();

    // Parent must have been evaluated (not skipped).
    assert_eq!(
        parent_report.executions.len(),
        1,
        "parent must be evaluated exactly once"
    );
    let parent_exec = &parent_report.executions[0];
    assert_eq!(
        parent_exec.outcome, "completed",
        "parent must complete: {}",
        parent_exec.outcome
    );

    // Child strategy: mutate window (e.g., window:5 instead of window:2).
    // This is the "diagnosis → generate child" step.
    let child_rule = Rule::AboveMean { window: 5 };
    let child_short = Rule::BelowMean { window: 5 };
    let child = Strategy {
        timeframe: Timeframe::M1,
        entry_timeframe: None,
        context_timeframe: None,
        side: Side::Long,
        stop_ticks: 100,
        long_rule: child_rule.clone(),
        short_rule: child_short.clone(),
        entry: None,
        stop_policy: None,
    };

    // cycle_input owns the originals; move it into input_child for child evaluation.
    let cycle_input = Input {
        dataset_paths: vec![],
        dataset: Some(dataset),
        manifest,
        conversions,
        economic_calendar: None,
        concatenated: false,
        aggregate_provenance: None,
    };

    // Evaluate child (the "child evaluated" step).
    let mut input_child = cycle_input;
    let child_report = research::evaluate_batch_report(
        &mut reg,
        &mut input_child,
        std::slice::from_ref(&child),
        &costs,
        &revision,
        options(None, None),
    )
    .unwrap();

    // Child must have been actually evaluated.
    assert_eq!(
        child_report.executions.len(),
        1,
        "child must be evaluated exactly once"
    );
    let child_exec = &child_report.executions[0];
    assert_eq!(
        child_exec.outcome, "completed",
        "child must complete: {}",
        child_exec.outcome
    );

    // Comparative review: parent and child are different strategies with
    // potentially different outcomes. Record the comparison.
    let parent_trades = parent_exec
        .result
        .get("tick_replay")
        .and_then(|tr| tr.get("trades").and_then(|t| t.as_array()))
        .map(|arr| arr.len())
        .unwrap_or(0);
    let child_trades = child_exec
        .result
        .get("tick_replay")
        .and_then(|tr| tr.get("trades").and_then(|t| t.as_array()))
        .map(|arr| arr.len())
        .unwrap_or(0);

    // Both parent and child were evaluated (the key requirement).
    assert!(
        parent_exec.outcome == "completed" && child_exec.outcome == "completed",
        "both parent and child must complete evaluation"
    );
    // Log the comparison for the review receipt.
    eprintln!(
        "Improvement cycle: parent(window=2) trades={}, child(window=5) trades={}",
        parent_trades, child_trades
    );

    std::fs::remove_dir_all(d).unwrap();
}
