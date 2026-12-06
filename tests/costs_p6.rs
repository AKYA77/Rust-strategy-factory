use rust_strategy_factory::{
    contracts::{Conversion, Profile, Side},
    data::Tick,
    orders::{Kind, Order, market_price},
    tick_engine::Costs,
};

fn eurusd_profile() -> Profile {
    Profile::synthetic("EURUSD").unwrap()
}

fn usdjpy_profile() -> Profile {
    Profile::synthetic("USDJPY").unwrap()
}

fn default_costs() -> Costs {
    Costs::default()
}

fn test_tick(bid: i64, ask: i64) -> Tick {
    Tick {
        timestamp_ms: 0,
        sequence: 0,
        bid,
        ask,
    }
}

#[test]
fn two_two_cost_model_has_fixed_spread_and_slippage_floor() {
    let c = default_costs();
    assert_eq!(c.spread_floor_pips, 2);
    assert_eq!(c.slippage_pips, 2);
    assert_eq!(c.commission_micro_usd_per_lot_per_fill, 0);
    assert_eq!(c.version, "bid-anchored-floor-v1");
}

#[test]
fn slippage_is_applied_outward_on_fill() {
    let p = eurusd_profile();
    let c = default_costs();
    let tick = test_tick(100000, 100050);
    let long_price = market_price(&p, &c, tick.clone(), Side::Long).unwrap();
    assert_eq!(long_price, 100070);
    let short_price = market_price(&p, &c, tick, Side::Short).unwrap();
    assert_eq!(short_price, 99980);
}

#[test]
fn spread_floor_is_applied_when_market_spread_is_too_narrow() {
    let p = eurusd_profile();
    let c = default_costs();
    let tick = test_tick(100000, 100005);
    let long_price = market_price(&p, &c, tick.clone(), Side::Long).unwrap();
    assert_eq!(long_price, 100040);
    let short_price = market_price(&p, &c, tick, Side::Short).unwrap();
    assert_eq!(short_price, 99980);
}

#[test]
fn stress_wide_spread_is_preserved_not_floored_on_top() {
    let p = eurusd_profile();
    let c = default_costs();
    let tick = test_tick(100000, 1000000);
    let long_price = market_price(&p, &c, tick.clone(), Side::Long).unwrap();
    assert_eq!(long_price, 1000020);
    let short_price = market_price(&p, &c, tick, Side::Short).unwrap();
    assert_eq!(short_price, 99980);
}

#[test]
fn usdjpy_cost_model_uses_its_own_pip_tick_ratio() {
    let p = usdjpy_profile();
    let c = default_costs();
    let tick = test_tick(150000, 150005);
    let long_price = market_price(&p, &c, tick.clone(), Side::Long).unwrap();
    assert_eq!(long_price, 150040);
}

#[test]
fn usd_quoted_instruments_use_identity_conversion() {
    let p = eurusd_profile();
    let fx = Conversion::usd();
    fx.validate(&p, 0, 60_000).unwrap();
}

#[test]
fn non_usd_quotes_require_explicit_timestamped_conversion() {
    let p = usdjpy_profile();
    let fx = Conversion::usd();
    assert!(fx.validate(&p, 0, 60_000).is_err());
    let fx = Conversion {
        usd_num: 1,
        quote_den: 100,
        as_of_ms: 0,
    };
    assert!(fx.validate(&p, 0, 60_000).is_ok());
}

#[test]
fn order_submission_validates_costs_against_profile() {
    let p = eurusd_profile();
    let c = default_costs();
    let tick = test_tick(100000, 100050);
    let order = Order::submit(&p, &c, Side::Long, Kind::Market, 100, tick, 3600000).unwrap();
    assert_eq!(
        order.state(),
        &rust_strategy_factory::orders::State::Pending
    );
    assert_eq!(order.side(), Side::Long);
}

#[test]
fn order_submission_rejects_volume_below_minimum() {
    let p = eurusd_profile();
    let c = default_costs();
    let tick = test_tick(100000, 100050);
    let order = Order::submit(&p, &c, Side::Long, Kind::Market, 1, tick, 3600000);
    assert!(order.is_err());
}

#[test]
fn order_state_transitions_are_deterministic() {
    let p = eurusd_profile();
    let c = default_costs();
    let tick = test_tick(100000, 100050);
    let mut order = Order::submit(&p, &c, Side::Long, Kind::Market, 100, tick, 3600000).unwrap();
    assert!(matches!(
        order.state(),
        rust_strategy_factory::orders::State::Pending
    ));
    // Fill at market price
    let fill_tick = Tick {
        timestamp_ms: 1000,
        sequence: 1,
        bid: 100000,
        ask: 100070,
    };
    let result = order.on_quote(&p, &c, fill_tick).unwrap();
    assert!(result.is_some());
    assert!(matches!(
        order.state(),
        rust_strategy_factory::orders::State::Filled { .. }
    ));
}
