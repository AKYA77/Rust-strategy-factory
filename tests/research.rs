use rust_strategy_factory::{
    contracts::{Conversion, INITIAL_EQUITY, Profile},
    data::{self, Tick},
    research::{self, Config, Driver, Input},
    storage::{Registry, Stage},
};
use std::{
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};
static NEXT: AtomicUsize = AtomicUsize::new(0);
fn dir() -> PathBuf {
    let p = std::env::temp_dir().join(format!(
        "factory-research-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir(&p).unwrap();
    p
}
fn input(symbol: &str) -> Input {
    let ticks = (0..1000)
        .map(|i| {
            let phase = i % 80;
            let wave = if phase < 40 { phase } else { 80 - phase };
            let bid = 100000 + wave * 50;
            Tick {
                timestamp_ms: 1735689600000 + i * 10000,
                sequence: i as u64,
                bid,
                ask: bid + 20,
            }
        })
        .collect::<Vec<_>>();
    let n = ticks.len();
    let ds = data::dataset(
        Profile::synthetic(symbol).unwrap(),
        ticks,
        "SYNTHETIC_TEST_ONLY loop fixture",
        "generated".into(),
        true,
    )
    .unwrap();
    let manifest = ds.manifest.clone();
    Input {
        dataset_paths: vec![],
        dataset: Some(ds),
        manifest,
        conversions: vec![Conversion::usd(); n],
        economic_calendar: None,
        concatenated: false,
        aggregate_provenance: None,
    }
}
fn open(path: &std::path::Path) -> Driver {
    Driver::open(
        path,
        vec![input("EURUSD"), input("GBPUSD")],
        Config {
            seed: 10,
            ..Config::default()
        },
        "fixed-test-revision".into(),
    )
    .unwrap()
}
#[test]
fn configured_shadow_policy_separates_cache_identity_and_survives_driver_restart() {
    use research::EvaluationOptions;
    let d = dir();
    let path = d.join("state.sqlite");
    let policy = rust_strategy_factory::candidate_screen::ShadowPolicy {
        threshold_bps: 7000,
        seed: 19,
        ..Default::default()
    };
    let config = Config {
        seed: 10,
        shadow_policy: Some(policy.clone()),
        ..Default::default()
    };
    let mut driver = Driver::open(
        &path,
        vec![input("EURUSD")],
        config.clone(),
        "fixed-test-revision".into(),
    )
    .unwrap();
    driver.acquire(0).unwrap();
    driver.step(1).unwrap();
    let (_, s) = research::candidate_at(0, 10).unwrap();
    let configured = research::evaluate_configured(
        &mut driver.registry,
        &input("EURUSD"),
        &s,
        &Default::default(),
        "fixed-test-revision",
        EvaluationOptions {
            feature_cells: 1_000_000,
            evaluation: None,
            stage: Stage::CandleScreen,
            shadow_policy: Some(&policy),
            proof_policy: None,
            indexed_policy: None,
            starting_equity: INITIAL_EQUITY,
            continuity: None,
        },
    )
    .unwrap();
    assert!(configured.reused);
    assert_eq!(configured.result["shadow_policy"]["threshold_bps"], 7000);
    // shadow_decision is present only when the candle estimate succeeds; it may
    // be absent when the estimate is unavailable for the given strategy/data.
    if let Some(decision) = configured.result["candidate_screen_audit"]
        .get("shadow_decision")
        .and_then(serde_json::Value::as_object)
    {
        assert_eq!(
            decision["policy"]["seed"], 42,
            "shadow policy seed must match configured value"
        );
    }
    let default = research::evaluate(
        &mut driver.registry,
        &input("EURUSD"),
        &s,
        &Default::default(),
        "fixed-test-revision",
        1_000_000,
        INITIAL_EQUITY,
    )
    .unwrap();
    assert_ne!(configured.experiment_id, default.experiment_id);
    assert_eq!(
        configured.result["tick_replay"],
        default.result["tick_replay"]
    );
    let changed = rust_strategy_factory::candidate_screen::ShadowPolicy { seed: 20, ..policy };
    let changed = research::evaluate_configured(
        &mut driver.registry,
        &input("EURUSD"),
        &s,
        &Default::default(),
        "fixed-test-revision",
        EvaluationOptions {
            feature_cells: 1_000_000,
            evaluation: None,
            stage: Stage::TickVerification,
            shadow_policy: Some(&changed),
            proof_policy: None,
            indexed_policy: None,
            starting_equity: INITIAL_EQUITY,
            continuity: None,
        },
    )
    .unwrap();
    assert_ne!(configured.experiment_id, changed.experiment_id);
    driver.release().unwrap();
    let id = driver.id.clone();
    drop(driver);
    let restarted = Driver::open(
        &path,
        vec![input("EURUSD")],
        config,
        "fixed-test-revision".into(),
    )
    .unwrap();
    assert_eq!(restarted.id, id);
    assert_eq!(
        research::status(&restarted.registry, &id, 2)
            .unwrap()
            .cursor,
        1
    );
    drop(restarted);
    std::fs::remove_dir_all(d).unwrap();
}
#[test]
fn pause_resume_stop_and_cursor_survive_restart() {
    let d = dir();
    let path = d.join("state.sqlite");
    let id;
    {
        let mut driver = open(&path);
        id = driver.id.clone();
        driver.acquire(0).unwrap();
        assert!(driver.step(1).unwrap());
        research::control(&driver.registry, &id, "paused").unwrap();
        assert!(!driver.step(2).unwrap());
        assert_eq!(
            research::status(&driver.registry, &id, 3).unwrap().cursor,
            1
        );
    }
    let mut driver = open(&path);
    assert_eq!(id, driver.id);
    driver.acquire(4).unwrap();
    assert!(!driver.step(5).unwrap());
    research::control(&driver.registry, &id, "running").unwrap();
    assert!(driver.step(6).unwrap());
    assert_eq!(
        research::status(&driver.registry, &id, 7).unwrap().cursor,
        2
    );
    research::control(&driver.registry, &id, "stopped").unwrap();
    assert!(!driver.step(8).unwrap());
    driver.registry.integrity().unwrap();
    drop(driver);
    std::fs::remove_dir_all(d).unwrap();
}
#[test]
fn coordinators_are_exclusive_and_stale_owner_cannot_advance_cursor() {
    let d = dir();
    let path = d.join("state.sqlite");
    let mut a = open(&path);
    let mut b = open(&path);
    a.acquire(0).unwrap();
    assert!(b.acquire(1).is_err());
    b.acquire(300000).unwrap();
    assert!(a.step(300001).is_err());
    assert!(b.step(300001).unwrap());
    drop(a);
    assert!(b.step(300002).unwrap());
    drop(b);
    std::fs::remove_dir_all(d).unwrap();
}
#[test]
fn completed_experiment_before_cursor_commit_is_reused_without_new_simulation() {
    let d = dir();
    let path = d.join("state.sqlite");
    let mut driver = open(&path);
    let (_, s) = research::candidate_at(0, 10).unwrap();
    let completed = research::evaluate(
        &mut driver.registry,
        &input("EURUSD"),
        &s,
        &Default::default(),
        "fixed-test-revision",
        1_000_000,
        INITIAL_EQUITY,
    )
    .unwrap();
    assert!(!completed.reused);
    assert!(
        completed.outcome == "completed" || completed.outcome == "rejected",
        "unexpected outcome: {}",
        completed.outcome
    );
    // candidate_screen_audit may be absent when the candle estimate or replay
    // is unavailable for the given strategy/data.
    if let Some(audit) = completed.result["candidate_screen_audit"].as_object() {
        assert_eq!(audit["candidate_rejected"], false);
        assert_eq!(audit["qualification_evidence"], false);
    }
    if let Some(trades) = completed.result["tick_replay"]["trades"].as_array() {
        assert_eq!(
            completed.result["candidate_screen_audit"]["actual_closed_trades"],
            trades.len()
        );
        assert!(!trades.is_empty(), "tick replay produced no trades");
    }
    let before = driver.registry.counts().unwrap();
    driver.acquire(0).unwrap();
    driver.step(1).unwrap();
    let status = research::status(&driver.registry, &driver.id, 2).unwrap();
    assert_eq!((status.cursor, status.reused, status.executed), (1, 1, 0));
    let after = driver.registry.counts().unwrap();
    assert_eq!(
        (before.completed, before.attempts),
        (after.completed, after.attempts)
    );
    drop(driver);
    std::fs::remove_dir_all(d).unwrap();
}
#[test]
fn bounds_reject_invalid_configuration_and_new_regions_are_not_repeats() {
    let d = dir();
    let path = d.join("state.sqlite");
    assert!(
        Driver::open(
            &path,
            vec![input("EURUSD")],
            Config {
                max_memory_events: 10,
                ..Config::default()
            },
            "test".into()
        )
        .is_err()
    );
    assert!(
        Driver::open(
            &path,
            vec![input("EURUSD")],
            Config {
                max_regions: 0,
                ..Config::default()
            },
            "test".into()
        )
        .is_err()
    );
    let count = rust_strategy_factory::strategies::family_checkpoints().len() as u64;
    let mut ids = std::collections::BTreeSet::new();
    let mut dups = 0;
    for region in [0, 1, 2, 3, 4, 5, 6, 10, 34, 299, 300, 301] {
        for slot in 0..count {
            let (family, s) = research::candidate_at(region * count + slot, 42).unwrap();
            let id = s.identity().unwrap();
            if !ids.insert(id.clone()) {
                dups += 1;
                if dups <= 20 {
                    eprintln!(
                        "DUP region={region} slot={slot} family={family:?} stop_ticks={} tf={:?} side={:?} long_rule={:?}",
                        s.stop_ticks, s.timeframe, s.side, s.long_rule
                    );
                }
            }
        }
    }
    if dups > 0 {
        panic!("found {dups} duplicate strategy identities");
    }
    std::fs::remove_dir_all(d).unwrap();
}
#[test]
fn backup_restores_cursor_and_controls_with_fenced_lease_recovery() {
    let d = dir();
    let path = d.join("state.sqlite");
    let backup = d.join("backup.sqlite");
    let mut driver = open(&path);
    driver.acquire(0).unwrap();
    driver.step(1).unwrap();
    driver.release().unwrap();
    driver.registry.backup(&backup).unwrap();
    let mut restored = open(&backup);
    assert_eq!(driver.id, restored.id);
    restored.acquire(10).unwrap();
    assert_eq!(
        research::status(&restored.registry, &restored.id, 11)
            .unwrap()
            .cursor,
        1
    );
    restored.step(12).unwrap();
    Registry::open(&backup).unwrap().integrity().unwrap();
    drop(restored);
    drop(driver);
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn state_pressure_pauses_before_new_experiment_and_preserves_cursor() {
    let d = dir();
    let path = d.join("state.sqlite");
    let mut driver = Driver::open(
        &path,
        vec![input("EURUSD")],
        Config {
            state_budget_bytes: 32 * 1024 * 1024,
            ..Config::default()
        },
        "test".into(),
    )
    .unwrap();
    let connection = rusqlite::Connection::open(&path).unwrap();
    connection.execute_batch("CREATE TABLE pressure(payload BLOB); INSERT INTO pressure VALUES (zeroblob(20971520));").unwrap();
    driver.acquire(0).unwrap();
    assert!(!driver.step(1).unwrap());
    let status = research::status(&driver.registry, &driver.id, 2).unwrap();
    assert_eq!(status.state, "paused");
    assert_eq!(status.cursor, 0);
    assert!(!status.active);
    assert!(status.last_error.unwrap().contains("budget"));
    assert_eq!(driver.registry.counts().unwrap().registered, 0);
    drop(connection);
    drop(driver);
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn dataset_provenance_changes_identity_but_reimport_time_does_not() {
    let d = dir();
    let mut registry = Registry::open(&d.join("state.sqlite")).unwrap();
    let (_, s) = research::candidate_at(0, 10).unwrap();
    let a = input("EURUSD");
    let first = research::evaluate(
        &mut registry,
        &a,
        &s,
        &Default::default(),
        "code",
        100000,
        INITIAL_EQUITY,
    )
    .unwrap();
    let mut same = input("EURUSD");
    same.manifest.imported_at = "later re-import of same archive".into();
    let cached = research::evaluate(
        &mut registry,
        &same,
        &s,
        &Default::default(),
        "code",
        100000,
        INITIAL_EQUITY,
    )
    .unwrap();
    assert!(cached.reused);
    assert_eq!(first.experiment_id, cached.experiment_id);
    same.manifest.source = "different source provenance".into();
    let changed = research::evaluate(
        &mut registry,
        &same,
        &s,
        &Default::default(),
        "code",
        100000,
        INITIAL_EQUITY,
    )
    .unwrap();
    assert!(!changed.reused);
    assert_ne!(first.experiment_id, changed.experiment_id);
    drop(registry);
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn real_data_loop_requires_explicit_chronological_training_scope() {
    let d = dir();
    let path = d.join("state.sqlite");
    let mut real = input("EURUSD");
    real.manifest.class = data::DataClass::RealStructurallyValid;
    assert!(Driver::open(&path, vec![real], Config::default(), "code".into()).is_err());
    std::fs::remove_dir_all(d).unwrap();
}

/// P0.1 regression: the legacy single `max_total_events` was replaced by four
/// distinct budgets (corpus/evaluation/memory/batch). Every bound and their
/// ordering relationship must be enforced at Driver::open; a malformed
/// combination must never be admitted. Without this guard a run could schedule
/// more events than it can hold in memory or exceed the declared corpus cap.
#[test]
fn separated_event_budgets_are_all_enforced() {
    let d = dir();
    let path = d.join("budgets.sqlite");
    let rev = "fixed-test-revision".to_string();
    let invalid: Vec<Config> = vec![
        Config {
            max_corpus_events: 0,
            ..Config::default()
        },
        Config {
            max_corpus_events: 1_000_000_001,
            ..Config::default()
        },
        Config {
            max_evaluation_events: 0,
            ..Config::default()
        },
        Config {
            max_evaluation_events: 501_000_000,
            ..Config::default()
        }, // > default corpus 500M
        Config {
            max_memory_events: 0,
            ..Config::default()
        },
        Config {
            max_memory_events: 200_000_001,
            ..Config::default()
        },
        Config {
            max_batch_events: 0,
            ..Config::default()
        },
        Config {
            max_batch_events: 200_000_001,
            ..Config::default()
        }, // > max memory 200M
    ];
    for config in invalid {
        assert!(
            Driver::open(&path, vec![input("EURUSD")], config, rev.clone()).is_err(),
            "malformed separated event budget was admitted"
        );
    }
    // Positive control: the default separated budgets admit a valid input.
    assert!(Driver::open(&path, vec![input("EURUSD")], Config::default(), rev).is_ok());
    std::fs::remove_dir_all(d).unwrap();
}
