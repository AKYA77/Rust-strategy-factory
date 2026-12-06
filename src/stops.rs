//! Initial protective distance preparation. ATR never reprices an existing order/position.
use crate::{Result, candles::Candle, contracts::Profile, strategies::Strategy};
use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Policy {
    /// Fixed stop distance in ticks.
    Fixed { ticks: i64 },
    /// ATR-based adaptive stop distance.
    Atr { window: usize, multiple_bps: u32 },
    /// Take-profit target distance in ticks (independent from stop).
    Target { ticks: i64 },
}
impl Policy {
    pub fn validate(&self) -> Result<()> {
        match self {
            Self::Fixed { ticks } if (1..=1_000_000).contains(ticks) => Ok(()),
            Self::Atr {
                window,
                multiple_bps,
            } if (2..=100_000).contains(window) && (1..=100_000).contains(multiple_bps) => Ok(()),
            Self::Target { ticks } if (1..=1_000_000).contains(ticks) => Ok(()),
            _ => Err("invalid stop/target policy".into()),
        }
    }
}

/// Convert pips to ticks using the instrument profile.
/// 1 pip = `profile.pip / profile.tick` ticks (exact integer division).
pub fn pips_to_ticks(p: &Profile, pips: i64) -> Result<i64> {
    p.validate()?;
    let ticks_per_pip = p.pip / p.tick;
    pips.checked_mul(ticks_per_pip)
        .ok_or("pip-to-tick conversion overflow".into())
}

/// Convert ticks to price units using the instrument profile.
/// `ticks * profile.tick` price units.
pub fn ticks_to_price_units(p: &Profile, ticks: i64) -> Result<i64> {
    p.validate()?;
    ticks
        .checked_mul(p.tick)
        .ok_or("tick-to-price conversion overflow".into())
}

/// Convert price units to pips (rounded toward zero).
pub fn price_units_to_pips(p: &Profile, units: i64) -> Result<i64> {
    p.validate()?;
    units
        .checked_div(p.pip)
        .ok_or("price-to-pip conversion overflow".into())
}

/// R-multiple take-profit: target ticks = stop_ticks × rr_numerator / rr_denominator.
pub fn target_from_rr(stop_ticks: i64, rr_numerator: i64, rr_denominator: i64) -> Result<i64> {
    if stop_ticks <= 0 || rr_numerator <= 0 || rr_denominator <= 0 {
        return Err("invalid R-multiple inputs".into());
    }
    stop_ticks
        .checked_mul(rr_numerator)
        .and_then(|v| v.checked_div(rr_denominator))
        .ok_or("R-multiple overflow".into())
        .and_then(|t| {
            if t == 0 {
                Err("R-multiple rounds to zero target".into())
            } else {
                Ok(t)
            }
        })
}
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Distance {
    Warmup,
    Ready(i64),
    ExceedsBudget,
}
impl Distance {
    pub fn rejection(self) -> &'static str {
        match self {
            Self::Warmup => "ATR stop warmup unavailable",
            Self::ExceedsBudget => "ATR stop exceeds distance representation/grammar budget",
            Self::Ready(_) => "stop distance ready",
        }
    }
}
#[derive(Debug)]
pub enum Prepared {
    Fixed(i64),
    Adaptive(Vec<Distance>),
}
impl Prepared {
    pub fn at(&self, index: usize) -> Distance {
        match self {
            Self::Fixed(distance) => Distance::Ready(*distance),
            Self::Adaptive(values) => values.get(index).copied().unwrap_or(Distance::Warmup),
        }
    }
}
fn ceil(n: i128, d: i128) -> i128 {
    n / d + i128::from(n % d != 0)
}
pub fn prepare(strategy: &Strategy, profile: &Profile, candles: &[Candle]) -> Result<Prepared> {
    profile.validate()?;
    if !(1..=1_000_000).contains(&strategy.stop_ticks) {
        return Err("stop floor outside grammar budget".into());
    }
    let Some(policy) = &strategy.stop_policy else {
        if strategy.stop_ticks < profile.min_stop_ticks {
            return Err("stop below profile minimum".into());
        }
        return Ok(Prepared::Fixed(
            strategy
                .stop_ticks
                .checked_mul(profile.tick)
                .ok_or("stop overflow")?,
        ));
    };
    policy.validate()?;
    let floor = strategy.stop_ticks.max(profile.min_stop_ticks).max(1) as i128;
    if floor > 1_000_000 {
        return Err("profile minimum exceeds stop grammar budget".into());
    }
    match policy {
        Policy::Fixed { ticks } => {
            let effective = (*ticks).max(profile.min_stop_ticks).max(1);
            if effective > 1_000_000 {
                return Err("fixed stop exceeds grammar budget".into());
            }
            Ok(Prepared::Fixed(
                effective.checked_mul(profile.tick).ok_or("stop overflow")?,
            ))
        }
        Policy::Atr {
            window,
            multiple_bps,
        } => {
            let values = crate::indicators::atr_outward(candles, *window)?;
            Ok(Prepared::Adaptive(
                values
                    .into_iter()
                    .map(|atr| {
                        let Some(atr) = atr else {
                            return Distance::Warmup;
                        };
                        let units = ceil(atr as i128 * *multiple_bps as i128, 10000);
                        let ticks = ceil(units, profile.tick as i128).max(floor);
                        if ticks > 1_000_000 {
                            return Distance::ExceedsBudget;
                        }
                        match i64::try_from(ticks * profile.tick as i128) {
                            Ok(distance) => Distance::Ready(distance),
                            Err(_) => Distance::ExceedsBudget,
                        }
                    })
                    .collect(),
            ))
        }
        Policy::Target { .. } => {
            Err("Target policy is a take-profit, not a stop; use stop_policy for stops".into())
        }
    }
}
