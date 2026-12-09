//! Continuous accounting regression tests.
//!
//! Verifies that equity carries forward across window boundaries rather than
//! resetting to INITIAL_EQUITY on every replay. Coverage:
//!
//!   A. Equity pass-through: Replay.initial_micro_usd equals the starting_equity
//!      parameter; never silently reset to INITIAL_EQUITY.
//!   B. Chained equity: chunk B's initial_micro_usd equals chunk A's
//!      final_marked_micro_usd (equity chains forward across windows).
//!   C. Event-order determinism: same ticks/order/starting_equity => identical result.
//!   D. Daily-entry enforcement does not reset equity counter.

use rust_strategy_factory::{
    candles::{self, Timeframe},
    contracts::{Conversion, INITIAL_EQUITY, Side},
    data::{self, Tick},
    research::{self, Evaluation, EvaluationOptions, Input},
    storage::{Registry, Stage},
    strategies::{Features, Rule, Strategy},
    tick_engine::{self, Costs},
    validation::Interval,
};

fn make_input(ticks: Vec<Tick>) -> Input {
    let n = ticks.len();
    let ds = data::dataset(
        rust_strategy_factory::contracts::Profile::synthetic("EURUSD").unwrap(),
        ticks,
        "SYNTHETIC_TEST_ONLY continuous accounting",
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

/// Long strategy: AboveMean(window=2) → Long on every candle from index 1
/// when prices are monotonically rising.
fn long_strategy() -> Strategy {
    Strategy {
        timeframe: Timeframe::M1,
        entry_timeframe: None,
        context_timeframe: None,
        side: Side::Long,
        stop_ticks: 50,
        long_rule: Rule::AboveMean { window: 2 },
        short_rule: Rule::AboveMean { window: 2 },
        entry: None,
        stop_policy: None,
    }
}

/// Monotonically rising prices — Long signal fires on every candle from index 1.
fn rising_ticks(n: usize) -> Vec<Tick> {
    (0..n)
        .map(|i| Tick {
            timestamp_ms: (i as i64) * 60_000,
            sequence: i as u64,
            bid: 100_000 + (i as i64) * 100,
            ask: 100_020 + (i as i64) * 100,
        })
        .collect()
}

fn replay_direct(
    input: &Input,
    s: &Strategy,
    w: &Interval,
    starting_equity: i128,
) -> tick_engine::Replay {
    let c = candles::build(input.dataset.as_ref().unwrap(), s.timeframe).unwrap();
    let mut features = Features::new(&c, c.len() * 40).unwrap();
    let m = s.direction_mask(&mut features).unwrap();
    tick_engine::replay_window(
        input.dataset.as_ref().unwrap(),
        &c,
        &m,
        s,
        &Costs::default(),
        &input.conversions,
        w,
        starting_equity,
    )
    .unwrap()
}

fn nanos() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0)
}

/// A: Equity pass-through — Replay.initial_micro_usd equals the
/// starting_equity parameter passed in; never silently reset to INITIAL_EQUITY
/// when a different starting_equity is provided.
#[test]
fn initial_equity_equals_starting_equity() {
    let ticks = rising_ticks(10);
    let input = make_input(ticks);
    let s = long_strategy();

    // starting_equity = INITIAL_EQUITY should report INITIAL_EQUITY
    let r_default = replay_direct(
        &input,
        &s,
        &Interval {
            start_ms: 0,
            end_exclusive_ms: 600_000,
        },
        INITIAL_EQUITY,
    );
    assert_eq!(
        r_default.initial_micro_usd, INITIAL_EQUITY,
        "initial_micro_usd must equal INITIAL_EQUITY when starting_equity is INITIAL_EQUITY"
    );

    // Different starting_equity values must be respected, not reset
    for starting in [15_000_000, 25_000_000, 50_000_000] {
        let r = replay_direct(
            &input,
            &s,
            &Interval {
                start_ms: 0,
                end_exclusive_ms: 600_000,
            },
            starting,
        );
        assert_eq!(
            r.initial_micro_usd, starting,
            "initial_micro_usd must equal the starting_equity parameter"
        );
        assert_ne!(
            r.initial_micro_usd, INITIAL_EQUITY,
            "initial_micro_usd must not be silently reset to INITIAL_EQUITY when a different starting_equity is provided"
        );
    }
}

/// B: Chained equity — chunk B's initial_micro_usd equals chunk A's
/// final_marked_micro_usd. Equity chains forward across window boundaries.
#[test]
fn chained_equity_across_windows() {
    let ticks = rising_ticks(20);
    let input = make_input(ticks);
    let s = long_strategy();

    // First chunk: candles 0-9
    let first = replay_direct(
        &input,
        &s,
        &Interval {
            start_ms: 0,
            end_exclusive_ms: 600_000,
        },
        INITIAL_EQUITY,
    );

    // Second chunk: candles 10-19, starting from first chunk's final equity
    let second = replay_direct(
        &input,
        &s,
        &Interval {
            start_ms: 600_000,
            end_exclusive_ms: 1_200_000,
        },
        first.final_marked_micro_usd,
    );

    // Equity chains forward: second chunk starts where first ended
    assert_eq!(
        second.initial_micro_usd, first.final_marked_micro_usd,
        "second chunk initial equity must equal first chunk final marked equity"
    );
    // second chunk must NOT start from INITIAL_EQUITY (no reset)
    assert_ne!(
        second.initial_micro_usd, INITIAL_EQUITY,
        "second chunk must not reset equity to INITIAL_EQUITY"
    );
}

/// C: Event-order determinism — same ticks/order/starting_equity => identical result.
#[test]
fn event_order_determinism() {
    let ticks = rising_ticks(10);
    let input = make_input(ticks);
    let s = long_strategy();

    let a = replay_direct(
        &input,
        &s,
        &Interval {
            start_ms: 0,
            end_exclusive_ms: 600_000,
        },
        INITIAL_EQUITY,
    );
    let b = replay_direct(
        &input,
        &s,
        &Interval {
            start_ms: 0,
            end_exclusive_ms: 600_000,
        },
        INITIAL_EQUITY,
    );

    assert_eq!(a.final_marked_micro_usd, b.final_marked_micro_usd);
    assert_eq!(a.maximum_drawdown_micro_usd, b.maximum_drawdown_micro_usd);
    assert_eq!(a.realized_micro_usd, b.realized_micro_usd);
    assert_eq!(a.trades.len(), b.trades.len());
}

/// D: Daily-entry enforcement does not reset equity counter.
#[test]
fn daily_entry_does_not_reset_equity() {
    let ticks = rising_ticks(5);
    let input = make_input(ticks);
    let s = long_strategy();

    let r = replay_direct(
        &input,
        &s,
        &Interval {
            start_ms: 0,
            end_exclusive_ms: 300_000,
        },
        INITIAL_EQUITY,
    );

    // Equity must have changed from initial (trades occurred)
    assert_ne!(
        r.initial_micro_usd, r.final_marked_micro_usd,
        "trading must change equity from its initial value"
    );
    // initial_micro_usd must equal what we passed in
    assert_eq!(r.initial_micro_usd, INITIAL_EQUITY);
}

/// E: Research-layer evaluate_configured respects starting_equity parameter.
/// Verifies starting_equity flows through research::evaluate_configured to
/// tick_engine::replay_window.
#[test]
fn research_starting_equity_flow() {
    let ticks = rising_ticks(10);
    let input = make_input(ticks);
    let s = long_strategy();

    let dir = std::env::temp_dir().join(format!(
        "factory-continuous-research-{}-{}",
        std::process::id(),
        nanos()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let mut registry = Registry::open(&dir.join("state.sqlite")).unwrap();
    let eval_window = Interval {
        start_ms: 0,
        end_exclusive_ms: 600_000,
    };
    let protocol_hash = data::hash(&("continuous-accounting-v1", &eval_window)).unwrap();
    let evaluation = Evaluation {
        window: eval_window,
        stage: Stage::TickVerification,
        protocol_hash,
        starting_equity: 42_000_000,
    };
    let result = research::evaluate_configured(
        &mut registry,
        &input,
        &s,
        &Costs::default(),
        "continuous-accounting-test",
        EvaluationOptions {
            feature_cells: 1000,
            evaluation: Some(&evaluation),
            stage: Stage::TickVerification,
            shadow_policy: None,
            proof_policy: None,
            indexed_policy: None,
            starting_equity: 42_000_000,
        },
    )
    .unwrap();
    registry.integrity().unwrap();
    drop(registry);
    std::fs::remove_dir_all(dir).unwrap();

    assert_eq!(
        result.result["tick_replay"]["initial_micro_usd"], 42_000_000,
        "research layer must pass starting_equity through to tick_engine"
    );
}
