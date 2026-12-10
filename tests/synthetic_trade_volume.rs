//! Synthetic end-to-end trade-volume test.
//! Runs all 10 strategy families across all 7 instruments with multiple
//! synthetic market scenarios, counts resolved trades and distinct entry days,
//! and asserts the genuine daily-entry maximum (one entry per UTC day per strategy).
//! Diagnostic only: proves the engine produces trade volume, not scientific
//! qualification.
use rust_strategy_factory::{
    candles::Timeframe,
    contracts::{Conversion, INITIAL_EQUITY, Profile, Side},
    data::{self, Tick},
    research::{self, BatchOptions, EvaluationOptions, Input},
    storage::{Registry, Stage},
    strategies::{self, Rule, Strategy},
    tick_engine::Costs,
};
use std::collections::{BTreeMap, BTreeSet};

const BASE_MS: i64 = 1735689600000; // 2025-01-01T00:00:00Z (Monday)
const MINUTES_PER_YEAR: i64 = 525_600;
const INSTRUMENTS: [&str; 7] = [
    "EURUSD", "GBPUSD", "USDJPY", "USDCHF", "USDCAD", "AUDUSD", "NZDUSD",
];

fn trending_ticks(symbol: &str, n: u64, slope: i64) -> Vec<Tick> {
    let profile = Profile::synthetic(symbol).unwrap();
    (0..n)
        .map(|i| {
            let price = 100_000i64 + (i as i64) * slope;
            Tick {
                timestamp_ms: BASE_MS + (i as i64) * 60_000,
                sequence: i,
                bid: price.max(1),
                ask: price.max(1) + profile.pip,
            }
        })
        .collect()
}

fn sideways_ticks(symbol: &str, n: u64) -> Vec<Tick> {
    let profile = Profile::synthetic(symbol).unwrap();
    (0..n)
        .map(|i| {
            let price = 100_000 + (i % 50) as i64 * 2;
            Tick {
                timestamp_ms: BASE_MS + (i as i64) * 60_000,
                sequence: i,
                bid: price.max(1),
                ask: price.max(1) + profile.pip,
            }
        })
        .collect()
}

fn build_input(symbol: &str, ticks: &[Tick]) -> Input {
    let profile = Profile::synthetic(symbol).unwrap();
    let dataset = data::dataset(
        profile.clone(),
        ticks.to_vec(),
        "SYNTHETIC_TEST_ONLY trade-volume",
        "generated".into(),
        true,
    )
    .unwrap();
    let manifest = dataset.manifest.clone();
    let conversions: Vec<Conversion> = ticks
        .iter()
        .map(|tick| {
            if profile.quote == "USD" {
                Ok(Conversion::usd())
            } else {
                Conversion::usd_account_from_usd_base_price(&profile, tick.bid, tick.timestamp_ms)
            }
        })
        .collect::<Result<Vec<_>, _>>()
        .expect("all conversions derive");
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

fn extract_trades(
    report: &rust_strategy_factory::research::BatchReport,
) -> Vec<(usize, i64, String)> {
    report
        .executions
        .iter()
        .enumerate()
        .filter_map(|(strategy_idx, e)| {
            e.result.get("tick_replay").and_then(|tr| {
                tr.get("trades")
                    .and_then(|t| t.as_array())
                    .map(|arr| (strategy_idx, arr))
            })
        })
        .flat_map(|(strategy_idx, arr)| {
            arr.iter().filter_map(move |trade| {
                let entry_ms = trade.get("entry_ms")?.as_i64()?;
                let side = trade.get("side")?.as_str()?.to_string();
                Some((strategy_idx, entry_ms, side))
            })
        })
        .collect()
}

fn count_distinct_entry_days(trades: &[(usize, i64, String)]) -> usize {
    let mut days: BTreeSet<i64> = BTreeSet::new();
    for (_, entry_ms, _) in trades {
        days.insert(entry_ms.div_euclid(86_400_000));
    }
    days.len()
}

#[test]
fn all_strategies_respect_daily_entry_maximum_on_synthetic_trend() {
    let d = std::env::temp_dir().join(format!("synthetic-daily-max-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    let mut reg = Registry::open(&d.join("volume.sqlite")).unwrap();
    let costs = Costs::default();
    let revision = research::compute_revision().unwrap();
    let strategies: Vec<Strategy> = strategies::generate();

    println!(
        "Running {} strategy candidates across {} instruments on synthetic trending data",
        strategies.len(),
        INSTRUMENTS.len()
    );

    let mut total_trades = 0usize;
    let mut total_distinct_days = 0usize;
    let mut violations = 0usize;
    let mut strategies_over_50 = 0usize;

    for symbol in INSTRUMENTS {
        let slope = if symbol == "USDJPY" { 20 } else { 2 };
        let ticks = trending_ticks(symbol, MINUTES_PER_YEAR as u64, slope);
        let mut input = build_input(symbol, &ticks);

        let report = research::evaluate_batch_report(
            &mut reg,
            &mut input,
            &strategies,
            &costs,
            &revision,
            BatchOptions {
                evaluation: EvaluationOptions {
                    feature_cells: 1_000_000,
                    evaluation: None,
                    stage: Stage::CandleScreen,
                    shadow_policy: None,
                    proof_policy: None,
                    indexed_policy: None,
                    starting_equity: INITIAL_EQUITY,
                    continuity: None,
                },
                state_budget_bytes: 1_000_000_000,
                training_end_ms: None,
            },
        )
        .unwrap_or_else(|e| panic!("{} evaluate_batch_report failed: {e}", symbol));

        let trades = extract_trades(&report);
        let distinct_days = count_distinct_entry_days(&trades);
        total_trades += trades.len();
        total_distinct_days += distinct_days;

        if trades.len() > distinct_days {
            violations += trades.len() - distinct_days;
            println!(
                "  DAILY-ENTRY VIOLATION {}: {} trades but {} distinct entry days",
                symbol,
                trades.len(),
                distinct_days
            );
        }

        let mut per_strategy_counts: BTreeMap<usize, usize> = BTreeMap::new();
        for (s, _, _) in &trades {
            *per_strategy_counts.entry(*s).or_insert(0) += 1;
        }
        let max_trades_one_strategy = per_strategy_counts.into_values().max().unwrap_or(0);

        if max_trades_one_strategy >= 50 {
            strategies_over_50 += 1;
        }

        println!(
            "  {} : {} trades, {} distinct entry days, max per strategy: {}",
            symbol,
            trades.len(),
            distinct_days,
            max_trades_one_strategy
        );
    }

    println!("\n=== SYNTHETIC DAILY-ENTRY RESULTS ===");
    println!("Total trades: {}", total_trades);
    println!("Total distinct entry days: {}", total_distinct_days);
    println!("Daily-entry violations: {}", violations);
    println!(
        "Instruments with a strategy >=50 trades: {}",
        strategies_over_50
    );

    std::fs::remove_dir_all(&d).unwrap();

    assert!(
        total_trades > 0,
        "no trades produced at all on synthetic trend"
    );
    assert_eq!(
        violations, 0,
        "daily-entry maximum violated: more trades than distinct entry days"
    );
    assert!(
        strategies_over_50 > 0,
        "no strategy reached 50 trades on synthetic trending data"
    );
}

#[test]
fn sideways_market_produces_limited_trades() {
    let d = std::env::temp_dir().join(format!("synthetic-sideways-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    let mut reg = Registry::open(&d.join("sideways.sqlite")).unwrap();
    let costs = Costs::default();
    let revision = research::compute_revision().unwrap();
    let strategies: Vec<Strategy> = strategies::generate();

    let mut total_trades = 0usize;
    for symbol in INSTRUMENTS {
        let ticks = sideways_ticks(symbol, MINUTES_PER_YEAR as u64);
        let mut input = build_input(symbol, &ticks);

        let report = research::evaluate_batch_report(
            &mut reg,
            &mut input,
            &strategies,
            &costs,
            &revision,
            BatchOptions {
                evaluation: EvaluationOptions {
                    feature_cells: 1_000_000,
                    evaluation: None,
                    stage: Stage::CandleScreen,
                    shadow_policy: None,
                    proof_policy: None,
                    indexed_policy: None,
                    starting_equity: INITIAL_EQUITY,
                    continuity: None,
                },
                state_budget_bytes: 1_000_000_000,
                training_end_ms: None,
            },
        )
        .unwrap_or_else(|e| panic!("{} sideways evaluate_batch_report failed: {e}", symbol));

        let trades = extract_trades(&report);
        total_trades += trades.len();

        let distinct_days = count_distinct_entry_days(&trades);
        assert!(
            trades.len() <= distinct_days,
            "{} sideways: {} trades exceed {} distinct entry days",
            symbol,
            trades.len(),
            distinct_days
        );
    }

    println!(
        "Sideways market: {} total trades across {} instruments",
        total_trades,
        INSTRUMENTS.len()
    );

    std::fs::remove_dir_all(&d).unwrap();
}

fn oscillating_ticks(symbol: &str, days: i64) -> Vec<Tick> {
    let profile = Profile::synthetic(symbol).unwrap();
    let mut ticks = Vec::new();
    let mut seq = 0u64;
    for day in 0..days {
        for minute in 0..390i64 {
            let phase = (day as f64 / 3.0 + minute as f64 / 390.0) * std::f64::consts::TAU;
            let price = 100_000 + (12.0 * phase.sin()).round() as i64 * 10;
            ticks.push(Tick {
                timestamp_ms: BASE_MS + (day * 390 + minute) * 60_000,
                sequence: seq,
                bid: price,
                ask: price + profile.pip,
            });
            seq += 1;
        }
    }
    ticks
}

#[test]
fn equal_rules_follow_configured_side_instead_of_conflict() {
    let d = std::env::temp_dir().join(format!("synthetic-equal-rules-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    let costs = Costs::default();
    let revision = research::compute_revision().unwrap();

    for (side, wanted) in [(Side::Long, "Long"), (Side::Short, "Short")] {
        let mut reg = Registry::open(&d.join("equal.sqlite")).unwrap();
        let strategies = vec![Strategy {
            timeframe: Timeframe::M1,
            entry_timeframe: None,
            context_timeframe: None,
            side,
            long_rule: Rule::AboveMean { window: 2 },
            short_rule: Rule::AboveMean { window: 2 },
            stop_ticks: 60,
            entry: None,
            stop_policy: None,
        }];
        let ticks = oscillating_ticks("EURUSD", 8);
        let mut input = build_input("EURUSD", &ticks);
        let report = research::evaluate_batch_report(
            &mut reg,
            &mut input,
            &strategies,
            &costs,
            &revision,
            BatchOptions {
                evaluation: EvaluationOptions {
                    feature_cells: 100_000,
                    evaluation: None,
                    stage: Stage::CandleScreen,
                    shadow_policy: None,
                    proof_policy: None,
                    indexed_policy: None,
                    starting_equity: INITIAL_EQUITY,
                    continuity: None,
                },
                state_budget_bytes: 256 * 1024 * 1024,
                training_end_ms: None,
            },
        )
        .unwrap();

        let trades = extract_trades(&report);
        assert!(!trades.is_empty(), "equal-rule {side:?} produced no trades");
        assert!(
            trades.iter().all(|(_, _, s)| s == wanted),
            "equal-rule {side:?} produced unexpected sides: {trades:?}"
        );
    }

    std::fs::remove_dir_all(&d).unwrap();
}
