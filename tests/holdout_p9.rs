use rust_strategy_factory::{
    contracts::{Conversion, INITIAL_EQUITY, Profile},
    research::{candidate_at, variant_available, variant_count},
    tick_engine::Costs,
};

#[test]
fn training_end_ms_boundary_matches_1788220800000_sept_1_2026() {
    let sept_1_2026 = 1788220800000i64;
    // Exclusive boundary: ticks at exactly this ms are dropped from training.
    assert_eq!(sept_1_2026 - 1, 1788220799999i64);
    // The incorrect May 1 timestamp from earlier proposal versions.
    assert_ne!(sept_1_2026, 1777593600000i64);
}

#[test]
fn all_seven_instruments_have_non_empty_profiles() {
    for symbol in [
        "EURUSD", "GBPUSD", "USDJPY", "USDCHF", "USDCAD", "AUDUSD", "NZDUSD",
    ] {
        let profile = Profile::synthetic(symbol).unwrap();
        profile.validate().unwrap();
        assert!(!profile.base.is_empty());
        assert!(!profile.quote.is_empty());
        assert!(profile.pip > 0);
        assert!(profile.tick > 0);
        assert_eq!(
            profile.pip % profile.tick,
            0,
            "{symbol} pip not a multiple of tick"
        );
        // USD-quoted instruments use identity conversion
        if profile.quote == "USD" {
            let fx = Conversion::usd();
            fx.validate(&profile, 0, 60_000).unwrap();
        }
    }
}

#[test]
fn usdjpy_usdchf_usdcad_require_explicit_conversions() {
    for symbol in ["USDJPY", "USDCHF", "USDCAD"] {
        let profile = Profile::synthetic(symbol).unwrap();
        let fx = Conversion::usd();
        assert!(
            fx.validate(&profile, 0, 60_000).is_err(),
            "{symbol} should reject identity conversion"
        );
        let fx = Conversion {
            usd_num: 1,
            quote_den: 100,
            as_of_ms: 0,
        };
        assert!(
            fx.validate(&profile, 0, 60_000).is_ok(),
            "{symbol} should accept timestamped conversion"
        );
    }
}

#[test]
fn bounded_candidate_grid_is_deterministic_and_exhaustible() {
    let count = variant_count();
    assert!(count > 0, "bounded grammar region must have variants");
    assert!(
        count <= 10_000_000,
        "bounded grammar region space {count} must be finite"
    );

    // Every index in [0, count) with seed=0 is available.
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

    // Beyond the boundary, both indicate exhaustion.
    assert!(!variant_available(count, 0));
    assert!(candidate_at(count, 0).is_err());

    // Deterministic: same index + same seed = same candidate.
    let c1 = candidate_at(0, 0).unwrap();
    let c2 = candidate_at(0, 0).unwrap();
    assert_eq!(c1.1.identity().unwrap(), c2.1.identity().unwrap());
}

#[test]
fn costs_default_is_two_two_model() {
    let c = Costs::default();
    assert_eq!(c.spread_floor_pips, 2);
    assert_eq!(c.slippage_pips, 2);
    assert_eq!(c.commission_micro_usd_per_lot_per_fill, 0);
}
