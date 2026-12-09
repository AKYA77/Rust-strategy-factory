use rust_strategy_factory::{
    candles::Timeframe,
    contracts::{Conversion, INITIAL_EQUITY, Profile, Side},
    stops::{self, Distance},
    strategies::{Rule, Strategy},
};

fn strategy() -> Strategy {
    Strategy {
        timeframe: Timeframe::M1,
        entry_timeframe: None,
        context_timeframe: None,
        side: Side::Long,
        stop_ticks: 30,
        long_rule: Rule::AboveMean { window: 2 },
        short_rule: Rule::BelowMean { window: 2 },
        entry: None,
        stop_policy: None,
    }
}

#[test]
fn fixed_stop_policy_validates_and_prepares() {
    let profile = Profile::synthetic("EURUSD").unwrap();
    let mut s = strategy();
    s.stop_policy = Some(stops::Policy::Fixed { ticks: 50 });
    let c = vec![];
    let prepared = stops::prepare(&s, &profile, &c).unwrap();
    assert_eq!(prepared.at(0), Distance::Ready(50));
}

#[test]
fn fixed_stop_below_profile_minimum_is_clamped() {
    let mut profile = Profile::synthetic("EURUSD").unwrap();
    profile.min_stop_ticks = 10;
    let mut s = strategy();
    s.stop_policy = Some(stops::Policy::Fixed { ticks: 3 });
    let c = vec![];
    let prepared = stops::prepare(&s, &profile, &c).unwrap();
    assert_eq!(prepared.at(0), Distance::Ready(10));
}

#[test]
fn fixed_stop_zero_ticks_is_rejected_at_validation() {
    let _profile = Profile::synthetic("EURUSD").unwrap();
    let mut s = strategy();
    s.stop_policy = Some(stops::Policy::Fixed { ticks: 0 });
    assert!(s.stop_policy.as_ref().unwrap().validate().is_err());
}

#[test]
fn fixed_stop_above_grammar_budget_is_rejected() {
    let profile = Profile::synthetic("EURUSD").unwrap();
    let mut s = strategy();
    s.stop_policy = Some(stops::Policy::Fixed { ticks: 2_000_000 });
    assert!(stops::prepare(&s, &profile, &[]).is_err());
}

#[test]
fn target_policy_is_rejected_as_stop_policy() {
    let profile = Profile::synthetic("EURUSD").unwrap();
    let mut s = strategy();
    s.stop_policy = Some(stops::Policy::Target { ticks: 100 });
    assert!(stops::prepare(&s, &profile, &[]).is_err());
}

#[test]
fn pips_to_ticks_conversion_is_exact() {
    let profile = Profile::synthetic("EURUSD").unwrap();
    assert_eq!(stops::pips_to_ticks(&profile, 1).unwrap(), 10);
    assert_eq!(stops::pips_to_ticks(&profile, 5).unwrap(), 50);
    assert_eq!(stops::pips_to_ticks(&profile, 100).unwrap(), 1000);

    let mut jpy = Profile::synthetic("USDJPY").unwrap();
    jpy.tick = 1;
    jpy.pip = 10;
    assert_eq!(stops::pips_to_ticks(&jpy, 1).unwrap(), 10);
}

#[test]
fn ticks_to_price_units_and_back_are_consistent() {
    let profile = Profile::synthetic("EURUSD").unwrap();
    let units = stops::ticks_to_price_units(&profile, 50).unwrap();
    assert_eq!(units, 50);
    let back = stops::price_units_to_pips(&profile, units).unwrap();
    assert_eq!(back, 5);
}

#[test]
fn target_from_rr_calculates_independent_take_profit() {
    assert_eq!(stops::target_from_rr(100, 3, 1).unwrap(), 300);
    assert_eq!(stops::target_from_rr(50, 2, 1).unwrap(), 100);
    assert_eq!(stops::target_from_rr(100, 3, 2).unwrap(), 150);
    assert!(stops::target_from_rr(0, 3, 1).is_err());
    assert!(stops::target_from_rr(100, 0, 1).is_err());
    assert!(stops::target_from_rr(100, 3, 0).is_err());
    assert!(stops::target_from_rr(1, 1, 100).is_err());
}

#[test]
fn all_seven_instruments_have_valid_profiles_and_conversions() {
    for symbol in [
        "EURUSD", "GBPUSD", "USDJPY", "USDCHF", "USDCAD", "AUDUSD", "NZDUSD",
    ] {
        let profile = Profile::synthetic(symbol).unwrap();
        profile.validate().unwrap();
        if profile.quote == "USD" {
            let fx = Conversion::usd();
            fx.validate(&profile, 0, 60_000).unwrap();
        }
        assert_eq!(
            profile.pip % profile.tick,
            0,
            "{symbol} pip not a multiple of tick"
        );
        let ticks_per_pip = stops::pips_to_ticks(&profile, 1).unwrap();
        assert!(ticks_per_pip > 0, "{symbol} zero ticks per pip");
    }
}

#[test]
fn usdjpy_usdchf_usdcad_conversions_use_explicit_rates_not_identity() {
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
