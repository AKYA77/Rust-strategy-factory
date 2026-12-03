//! Synthetic end-to-end trade-volume test.
//! Runs all 10 strategy families (Long + Short = 20 strategies) across all 7
//! instruments with strong trending synthetic data, counts resolved trades,
//! and reports which strategies reach 50+ trades per year.
//! Diagnostic only: proves the engine produces trade volume, not scientific
//! qualification.
use rust_strategy_factory::{
    contracts::{Conversion, Profile},
    data::{self, Tick},
    research::{self, BatchOptions, EvaluationOptions, Input},
    storage::{Registry, Stage},
    strategies::{self, Strategy},
    tick_engine::Costs,
};

const BASE_MS: i64 = 1735689600000; // 2025-01-01T00:00:00Z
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
    // USD-quoted instruments use the identity conversion; USD-base
    // non-USD-quote instruments (USDJPY/USDCHF/USDCAD) use the explicit
    // event-aligned reciprocal convention, never the USD identity sentinel.
    let conversions: Vec<Conversion> = ticks
        .iter()
        .map(|tick| {
            if profile.quote == "USD" {
                Ok(Conversion::usd())
            } else {
                Conversion::usd_account_from_usd_base_price(
                    &profile,
                    tick.bid,
                    tick.timestamp_ms,
                )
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

fn count_trades_per_strategy(report: &rust_strategy_factory::research::BatchReport) -> Vec<usize> {
    report
        .executions
        .iter()
        .filter_map(|e| e.result.get("tick_replay"))
        .filter_map(|tr| tr.get("trades").and_then(|t| t.as_array()))
        .map(|arr| arr.len())
        .collect()
}

#[test]
fn all_strategies_produce_trade_volume_on_synthetic_trend() {
    let d = std::env::temp_dir().join(format!("synthetic-trade-volume-{}", std::process::id()));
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
    let mut strategies_over_50 = 0usize;
    let mut results: Vec<(String, usize, usize)> = Vec::new();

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
                },
                state_budget_bytes: 1_000_000_000,
                training_end_ms: None,
            },
        )
        .unwrap_or_else(|e| panic!("{symbol} evaluate_batch_report failed: {e}"));

        let per_strategy = count_trades_per_strategy(&report);
        for (i, &tcount) in per_strategy.iter().enumerate() {
            total_trades += tcount;
            results.push((symbol.to_string(), i, tcount));
            if tcount >= 50 {
                strategies_over_50 += 1;
            }
        }
    }

    println!("\n=== SYNTHETIC TRADE VOLUME RESULTS ===");
    println!("Total trades across all strategies/instruments: {}", total_trades);
    println!(
        "Strategy-instrument combos with >=50 trades: {}",
        strategies_over_50
    );
    println!("\nPer-strategy trade counts:");
    for (symbol, idx, count) in &results {
        let marker = if *count >= 50 { ">>" } else { "  " };
        println!("  {} {}[{}] : {} trades", marker, symbol, idx, count);
    }

    std::fs::remove_dir_all(&d).unwrap();

    assert!(total_trades > 0, "no trades produced at all on synthetic trend");
    assert!(
        strategies_over_50 > 0,
        "no strategy reached 50 trades on synthetic trending data"
    );
}
