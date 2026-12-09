use indicators::DirectionMask;
use rust_strategy_factory::{
    candles::{Candle, Ohlc, Timeframe},
    contracts::{Conversion, INITIAL_EQUITY, Profile, Side},
    indicators,
    strategies::{self, Family, Features, Rule},
    tick_engine::{self, Costs},
};
use std::collections::{BTreeMap, BTreeSet};
fn fixture() -> Vec<Candle> {
    // Deterministic multi-regime fixture with known truth: every typed family
    // must produce a real signal cohort on at least one regime. Regimes stay
    // in a bounded range (~99500-100500) so prior-day levels are reachable.
    // ~5 days of 1-minute candles (7200 minutes).
    let mut px: Vec<i64> = Vec::new();
    let base: i64 = 100_000;
    // Day 1: range-bound oscillation
    for i in 0..1440 {
        px.push(base + ((i % 40) as i64 - 20) * 10 + if i % 17 == 0 { 400 } else { 0 });
    }
    // Day 2: mean-reverting oscillation around base
    for i in 0..1440 {
        px.push(base + ((i % 37) as i64 - 18) * 12 + if i % 13 == 0 { -300 } else { 0 });
    }
    // Day 3: sharp V-recovery around base
    for _ in 0..12 {
        for _ in 0..30 {
            px.push(*px.last().unwrap() - 150);
        }
        for _ in 0..30 {
            px.push(*px.last().unwrap() + 160);
        }
    }
    // Clamp day 3 back toward base
    for i in 0..360 {
        let target = base + ((i % 30) as i64 - 15) * 8;
        px.push(*px.last().unwrap() + (target - *px.last().unwrap()) / 4);
    }
    // Day 4-5: continued bounded oscillation around base
    for i in 0..1440 {
        px.push(base + ((i % 43) as i64 - 21) * 9 + if i % 19 == 0 { 250 } else { 0 });
    }
    for i in 0..1440 {
        px.push(base + ((i % 31) as i64 - 15) * 11 + if i % 11 == 0 { -200 } else { 0 });
    }
    px.iter()
        .enumerate()
        .map(|(i, &close)| {
            let wick = if i % 23 == 0 { 300 } else { 15 };
            Candle {
                start_ms: 1735689600000 + i as i64 * 60000,
                available_ms: 1735689660000 + i as i64 * 60000,
                publication_sequence: i as u64,
                bid: Ohlc {
                    open: close,
                    high: close + wick,
                    low: close - wick,
                    close,
                },
                ask: Ohlc {
                    open: close + 20,
                    high: close + wick + 20,
                    low: close - wick + 20,
                    close: close + 20,
                },
                events: 6,
            }
        })
        .collect()
}
#[test]
fn every_family_has_valid_unique_templates_and_actual_nonzero_signal_cohorts() {
    let candidates = strategies::family_checkpoints();
    assert_eq!(
        candidates.len(),
        Family::ALL.len(),
        "exactly ten family checkpoints"
    );
    let mut ids = BTreeSet::new();
    let mut counts = BTreeMap::new();
    let c = fixture();
    let mut f = Features::new(&c, c.len() * 40).unwrap();
    for candidate in &candidates {
        candidate.strategy.canonical().unwrap();
        let dm = candidate.strategy.direction_mask(&mut f).unwrap();
        let n = dm.count_actions();
        *counts.entry(candidate.family).or_insert(0) += n;
        assert!(
            ids.insert(candidate.strategy.identity().unwrap()),
            "duplicate checkpoint for {:?}",
            candidate.family
        );
    }
    for family in Family::ALL {
        if family == Family::OpeningRangeBreakout {
            // ORB requires a completed session range; the generic oscillating
            // fixture has no causal opening range. Covered by the ORB-specific
            // test below (no silent skip).
            continue;
        }
        assert!(counts[&family] > 0, "no signal cohort for {family:?}");
    }
    assert!(f.cache_hits > 0);
    assert!(f.feature_builds > 0);
}
#[test]
fn all_family_signals_are_prefix_causal_and_reusable() {
    let full = fixture();
    let half = full.len() / 2;
    let prefix = &full[..half];
    let mut f = Features::new(&full, full.len() * 40).unwrap();
    let mut p = Features::new(prefix, half * 40).unwrap();
    for candidate in strategies::family_checkpoints()
        .into_iter()
        .filter(|c| c.strategy.timeframe == Timeframe::M1)
    {
        let dm_a = candidate.strategy.direction_mask(&mut f).unwrap();
        let dm_b = candidate.strategy.direction_mask(&mut p).unwrap();
        for i in 0..prefix.len() {
            assert_eq!(
                dm_a.has_long(i),
                dm_b.has_long(i),
                "future leakage in {:?}",
                candidate.family
            );
        }
        assert_eq!(dm_a, candidate.strategy.direction_mask(&mut f).unwrap());
    }
}
#[test]
fn prior_extrema_exclude_current_bar_and_match_brute_force() {
    let high = [10, 9, 12, 7, 1000, 6, 8, 9];
    let low = [5, 4, 7, 2, -1000, 1, 3, 4];
    for window in 1..=4 {
        let (upper, lower) = indicators::prior_extrema(&high, &low, window).unwrap();
        for i in 0..high.len() {
            assert_eq!(
                upper[i],
                if i >= window {
                    high[i - window..i].iter().max().copied()
                } else {
                    None
                }
            );
            assert_eq!(
                lower[i],
                if i >= window {
                    low[i - window..i].iter().min().copied()
                } else {
                    None
                }
            );
        }
    }
}
#[test]
fn shared_cache_evicts_without_changing_results_and_rejects_oversized_roots() {
    let c = fixture();
    let mut tiny = Features::new(&c, c.len() * 3).unwrap();
    for window in 2..50 {
        let r = Rule::AboveMean { window };
        let a = tiny.signal(&r).unwrap();
        let b = Features::new(&c, c.len() * 3).unwrap().signal(&r).unwrap();
        assert_eq!(a, b);
    }
    let r = Rule::All(vec![
        Rule::AboveMean { window: 3 },
        Rule::RsiThreshold {
            window: 4,
            basis_points: 5000,
            above: true,
        },
        Rule::Donchian {
            window: 5,
            above: true,
        },
    ]);
    assert!(tiny.signal(&r).is_err());
}
#[test]
fn utc_session_masks_use_publication_hour_and_weekday_and_support_overnight() {
    let mut c = fixture();
    let time = |s| {
        chrono::DateTime::parse_from_rfc3339(s)
            .unwrap()
            .timestamp_millis()
    };
    for (bar, s) in c.iter_mut().zip([
        "2026-11-09T21:59:00Z",
        "2026-11-09T22:00:00Z",
        "2026-11-10T01:59:00Z",
        "2026-11-10T02:00:00Z",
        "2026-11-14T23:00:00Z",
    ]) {
        bar.available_ms = time(s);
    }
    c.truncate(5);
    let m = Features::new(&c, 100)
        .unwrap()
        .signal(&Rule::UtcSession {
            start_hour: 22,
            end_hour: 2,
            weekdays: 31,
        })
        .unwrap();
    assert_eq!(
        (0..5).map(|i| m.get(i)).collect::<Vec<_>>(),
        vec![false, true, true, false, false]
    );
    assert!(
        Rule::UtcSession {
            start_hour: 24,
            end_hour: 2,
            weekdays: 31
        }
        .canonical()
        .is_err()
    );
}

#[test]
fn every_family_reaches_nonzero_closed_tick_trades_on_actual_synthetic_events() {
    use rust_strategy_factory::{
        candles,
        candles::Timeframe,
        contracts::{Conversion, INITIAL_EQUITY, Profile},
        data::{self, Tick},
        strategies::Family,
        tick_engine::{self, Costs},
    };
    let bars = fixture();
    let mut ticks = Vec::new();
    for bar in &bars {
        for (offset, price) in [
            (0, bar.bid.open),
            (10000, bar.bid.high),
            (20000, bar.bid.low),
            (50000, bar.bid.close),
        ] {
            ticks.push(Tick {
                timestamp_ms: bar.start_ms + offset,
                sequence: ticks.len() as u64,
                bid: price,
                ask: price + 20,
            });
        }
    }
    ticks.push(Tick {
        timestamp_ms: bars.last().unwrap().start_ms + 60000,
        sequence: ticks.len() as u64,
        bid: 100000,
        ask: 100020,
    });
    let d = data::dataset(
        Profile::synthetic("EURUSD").unwrap(),
        ticks,
        "SYNTHETIC_TEST_ONLY family replay",
        "generated".into(),
        true,
    )
    .unwrap();
    let c = candles::build(&d, Timeframe::M1).unwrap();
    let mut f = Features::new(&c, c.len() * 40).unwrap();
    let candidates = strategies::family_checkpoints();
    for family in Family::ALL {
        // ORB needs a completed session range; the generic oscillating fixture has
        // no causal opening range. Use an explicit positive fixture for both the
        // signal and the tick replay (no silent skip).
        if family == Family::OpeningRangeBreakout {
            let base_ms = 1736146200000i64; // 2025-01-06T06:50:00Z
            let ticks: Vec<Tick> = (0..70)
                .map(|i| {
                    let price = match i {
                        20 => 100_050, // 07:10 window high
                        30 => 99_950,  // 07:20 window low
                        40 => 100_060, // 07:30 causal breakout
                        i if i > 40 => 100_060 + (i - 40) * 100,
                        _ => 100_000,
                    };
                    Tick {
                        timestamp_ms: base_ms + i * 60_000,
                        sequence: i as u64,
                        bid: price,
                        ask: price + 20,
                    }
                })
                .collect();
            let d = data::dataset(
                Profile::synthetic("EURUSD").unwrap(),
                ticks,
                "SYNTHETIC_TEST_ONLY orb families fixture",
                "generated".into(),
                true,
            )
            .unwrap();
            let c = candles::build(&d, Timeframe::M1).unwrap();
            let mut f = Features::new(&c, c.len() * 40).unwrap();
            let long_rule = Rule::OrbLongBreakout {
                window_minutes: 30,
                session_hour: 7,
            };
            let short_rule = Rule::OrbShortBreakout {
                window_minutes: 30,
                session_hour: 7,
            };
            let long_mask = f.signal(&long_rule).unwrap();
            let short_mask = f.signal(&short_rule).unwrap();
            let direction_mask = DirectionMask::from_bools(
                (0..c.len()).map(|i| long_mask.get(i)),
                (0..c.len()).map(|i| short_mask.get(i)),
            )
            .unwrap();
            assert!(
                direction_mask.count_actions() > 0,
                "ORB must produce at least one causal signal on a known completed range"
            );
            let strategy = candidates
                .iter()
                .find(|candidate| {
                    candidate.family == Family::OpeningRangeBreakout
                        && candidate.strategy.timeframe == Timeframe::M1
                        && candidate.strategy.side == rust_strategy_factory::contracts::Side::Long
                        && candidate.strategy.stop_ticks == 150
                })
                .expect("ORB M1 long checkpoint")
                .strategy
                .clone();
            let replay = tick_engine::replay(
                &d,
                &c,
                &direction_mask,
                &strategy,
                &Costs::default(),
                &vec![Conversion::usd(); d.ticks.len()],
                INITIAL_EQUITY,
            )
            .unwrap();
            assert!(
                !replay.trades.is_empty(),
                "ORB must reach a closed tick trade"
            );
            continue;
        }
        let strategy = candidates
            .iter()
            .find(|candidate| {
                candidate.family == family
                    && candidate.strategy.timeframe == Timeframe::M1
                    && candidate.strategy.side == rust_strategy_factory::contracts::Side::Long
                    && candidate.strategy.stop_ticks == 150
                    && f.signal(&candidate.strategy.long_rule).unwrap().count() > 0
            })
            .unwrap_or_else(|| {
                panic!("no signal-producing checkpoint for family {family:?} with stop_ticks 150")
            })
            .strategy
            .clone();
        let long_mask = f.signal(&strategy.long_rule).unwrap();
        let short_mask = f.signal(&strategy.short_rule).unwrap();
        let direction_mask = DirectionMask::from_bools(
            (0..c.len()).map(|i| long_mask.get(i)),
            (0..c.len()).map(|i| short_mask.get(i)),
        )
        .unwrap();
        let r = tick_engine::replay(
            &d,
            &c,
            &direction_mask,
            &strategy,
            &Costs::default(),
            &vec![Conversion::usd(); d.ticks.len()],
            INITIAL_EQUITY,
        )
        .unwrap();
        assert!(!r.trades.is_empty(), "no closed trades for {family:?}");
        let audit = rust_strategy_factory::screen::audit_replay(&d, &Costs::default(), &r).unwrap();
        assert!(audit.audited_trades > 0);
    }
}

#[test]
fn exactly_ten_family_checkpoints_are_fixed_and_reproducible() {
    let first = strategies::family_checkpoints();
    let second = strategies::family_checkpoints();
    assert_eq!(first.len(), 10, "exactly ten family checkpoints");
    assert_eq!(
        first.len(),
        second.len(),
        "checkpoints are deterministic across calls"
    );
    for (a, b) in first.iter().zip(second.iter()) {
        assert_eq!(
            a.family, b.family,
            "family mismatch in deterministic checkpoints"
        );
        assert_eq!(
            a.strategy.identity().unwrap(),
            b.strategy.identity().unwrap(),
            "identity mismatch in deterministic checkpoints"
        );
    }
    let families: Vec<_> = first.iter().map(|c| c.family).collect();
    for expected in strategies::Family::ALL {
        assert!(
            families.contains(&expected),
            "missing checkpoint for {expected:?}"
        );
    }
}

#[test]
fn family_checkpoint_scheduling_contract_is_deterministic_with_seed() {
    use rust_strategy_factory::research::candidate_at;
    // Same index + same seed → same candidate (deterministic).
    let a = candidate_at(0, 42).unwrap();
    let b = candidate_at(0, 42).unwrap();
    assert_eq!(a, b, "candidate_at is deterministic");
    // Ten checkpoints per region: index 0..10 covers all families in region 0.
    let families: std::collections::BTreeSet<strategies::Family> =
        (0..10).map(|i| candidate_at(i, 0).unwrap().0).collect();
    assert_eq!(families.len(), 10, "all ten families appear in region 0");
    for f in strategies::Family::ALL {
        assert!(families.contains(&f), "family {f:?} missing from region 0");
    }
}

#[test]
fn seven_instruments_times_ten_families_is_seventy_groups() {
    let instruments = [
        "EURUSD", "GBPUSD", "USDJPY", "USDCHF", "USDCAD", "AUDUSD", "NZDUSD",
    ];
    let families = strategies::Family::ALL.len();
    assert_eq!(families, 10, "ten research families");
    assert_eq!(
        instruments.len() * families,
        70,
        "70 instrument-family groups"
    );
    // Max-35 leaderboard: 5 per instrument × 7 instruments.
    assert_eq!(5 * instruments.len(), 35, "max-35 leaderboard");
}

#[test]
fn family_checkpoint_rules_are_canonical_and_compatible() {
    for candidate in strategies::family_checkpoints() {
        // Every checkpoint must canonicalize without error.
        candidate.strategy.canonical().unwrap();
        // Every checkpoint must produce a valid concept identity.
        let id = candidate.strategy.identity().unwrap();
        assert!(!id.is_empty(), "empty identity for {:?}", candidate.family);
        // Identity must be stable across calls.
        assert_eq!(
            candidate.strategy.identity().unwrap(),
            id,
            "identity not stable for {:?}",
            candidate.family
        );
    }
}

#[test]
fn cross_pair_divergence_is_divergence_not_trend_following() {
    // CrossPairDivergence long: price at Donchian low AND RSI above threshold
    // (bullish divergence - momentum not confirming the low).
    // CrossPairDivergence short: price at Donchian high AND RSI below threshold
    // (bearish divergence - momentum not confirming the high).
    // This is NOT trend-following: Rising/Falling were replaced with Donchian
    // price extremes so the rule fires on divergence, not trend continuation.
    let candidates = strategies::family_checkpoints();
    let cpd = candidates
        .iter()
        .find(|c| c.family == Family::CrossPairDivergence)
        .expect("CrossPairDivergence checkpoint exists");

    let long_rule_str = format!("{:?}", cpd.strategy.long_rule);
    let short_rule_str = format!("{:?}", cpd.strategy.short_rule);

    // Long must contain Donchian with above:false (price at low).
    assert!(
        long_rule_str.contains("Donchian"),
        "CrossPairDivergence long rule must use Donchian price extreme: {long_rule_str}"
    );
    assert!(
        long_rule_str.contains("above: false"),
        "CrossPairDivergence long rule must use Donchian low (above: false): {long_rule_str}"
    );
    // Short must contain Donchian with above:true (price at high).
    assert!(
        short_rule_str.contains("Donchian"),
        "CrossPairDivergence short rule must use Donchian price extreme: {short_rule_str}"
    );
    assert!(
        short_rule_str.contains("above: true"),
        "CrossPairDivergence short rule must use Donchian high (above: true): {short_rule_str}"
    );
    // Neither side should use Rising/Falling (trend-following momentum).
    assert!(
        !long_rule_str.contains("Rising") && !long_rule_str.contains("Falling"),
        "CrossPairDivergence long must not use trend-following Rising/Falling: {long_rule_str}"
    );
    assert!(
        !short_rule_str.contains("Rising") && !short_rule_str.contains("Falling"),
        "CrossPairDivergence short must not use trend-following Rising/Falling: {short_rule_str}"
    );
}

#[test]
fn parameter_grammar_covers_all_families() {
    for family in strategies::Family::ALL {
        let grammar = strategies::grammar_for_family(family);
        assert_eq!(grammar.family, family);
        assert!(
            !grammar.timeframes.is_empty(),
            "no timeframes for {family:?}"
        );
        assert!(
            !grammar.stop_ticks.is_empty(),
            "no stop_ticks for {family:?}"
        );
        assert!(
            !grammar.confirmations.is_empty(),
            "no confirmations for {family:?}"
        );
        assert!(
            !grammar.window_scales.is_empty(),
            "no window_scales for {family:?}"
        );
        assert!(
            grammar.window_range.0 < grammar.window_range.1,
            "invalid window_range for {family:?}"
        );
        assert!(
            grammar.lookback_range.0 < grammar.lookback_range.1,
            "invalid lookback_range for {family:?}"
        );
        assert!(
            grammar.basis_points_range.0 < grammar.basis_points_range.1,
            "invalid basis_points_range for {family:?}"
        );
        assert!(grammar.max_variants > 0, "zero max_variants for {family:?}");
    }
}

#[test]
fn parameter_grammar_total_variants_is_bounded() {
    let total = strategies::total_grammar_variants();
    assert!(total > 0, "total grammar variants must be positive");
    assert!(
        total <= 10_000_000,
        "total grammar variants {total} exceeds bounded grammar region space"
    );
    // 10 families × 468 variants each = 4,680
    assert_eq!(total, 4_680, "expected 10 families × 468 variants = 4,680");
}

#[test]
fn parameter_grammar_entry_policies_are_none_only() {
    // Current grammars use market-entry-only (None). No StopMarket entry
    // policies are enabled yet — that is a future extension.
    for family in strategies::Family::ALL {
        let grammar = strategies::grammar_for_family(family);
        assert_eq!(
            grammar.entry_policies,
            vec![None],
            "{family:?} entry_policies should be [None] (market entry only)"
        );
    }
}

#[test]
fn candidate_at_no_modulo_cycling_each_index_is_unique() {
    use rust_strategy_factory::research::candidate_at;
    // Without modulo, consecutive indices map to consecutive variants.
    let a = candidate_at(0, 0).unwrap();
    let b = candidate_at(1, 0).unwrap();
    let c = candidate_at(2, 0).unwrap();
    assert_ne!(a.1.identity().unwrap(), b.1.identity().unwrap());
    assert_ne!(b.1.identity().unwrap(), c.1.identity().unwrap());
    // Same index + same seed = same candidate (deterministic).
    let a2 = candidate_at(0, 0).unwrap();
    assert_eq!(a.1.identity().unwrap(), a2.1.identity().unwrap());
}

#[test]
fn candidate_at_exhaustion_returns_err_beyond_variant_count() {
    use rust_strategy_factory::research::{candidate_at, variant_count};
    let count = variant_count();
    // Index at count (with seed=0) is exhausted.
    assert!(candidate_at(count, 0).is_err());
    // Index at count-1 (with seed=0) is the last valid variant.
    assert!(candidate_at(count - 1, 0).is_ok());
    // Seed shifts the starting point; seed=count-1 means only index 0 is valid.
    assert!(candidate_at(0, count - 1).is_ok());
    assert!(candidate_at(1, count - 1).is_err());
}

#[test]
fn generate_variants_produces_unique_identities() {
    let variants = strategies::generate_variants();
    let mut seen = std::collections::BTreeSet::new();
    for candidate in &variants {
        let id = candidate.strategy.identity().unwrap();
        assert!(
            seen.insert(id),
            "duplicate variant identity for {:?}",
            candidate.family
        );
    }
    assert_eq!(
        variants.len(),
        5_850,
        "expected 10 families × 13 MTF combos × 5 stops × 3 confirmations × 3 scales = 5,850 bounded variants"
    );
}

#[test]
fn variant_count_matches_generate_variants_len() {
    // Regression guard: variant_count() must always agree with the actual
    // bounded variant grid produced by generate_variants(). A closed-form
    // product cannot capture context-timeframe variation or canonicalization
    // rejections, so delegate to the empirical count.
    assert_eq!(
        strategies::variant_count(),
        strategies::generate_variants().len(),
        "variant_count() must equal generate_variants().len()"
    );
    assert_eq!(strategies::variant_count(), 5_850);
}

#[test]
fn variant_available_matches_candidate_at_success() {
    use rust_strategy_factory::research::{candidate_at, variant_available};
    let count = strategies::generate_variants().len() as u64;
    for index in 0..count {
        assert!(
            variant_available(index, 0),
            "variant_available should be true for index {index}"
        );
        assert!(
            candidate_at(index, 0).is_ok(),
            "candidate_at should succeed for index {index}"
        );
    }
    // Beyond the count, both should indicate exhaustion.
    assert!(!variant_available(count, 0));
    assert!(candidate_at(count, 0).is_err());
}
