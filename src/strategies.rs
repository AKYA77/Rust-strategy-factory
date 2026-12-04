use crate::{
    Result,
    candles::{Candle, Timeframe},
    contracts::Side,
    data::hash,
    indicators::{Direction, DirectionMask, Mask, sma},
    sparse_mask::SparseMask,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Rule {
    AboveMean {
        window: usize,
    },
    BelowMean {
        window: usize,
    },
    Rising {
        lookback: usize,
    },
    Falling {
        lookback: usize,
    },
    MeanTrend {
        fast: usize,
        slow: usize,
        above: bool,
    },
    CrossMean {
        window: usize,
        above: bool,
    },
    RsiThreshold {
        window: usize,
        basis_points: u16,
        above: bool,
    },
    RsiCross {
        window: usize,
        basis_points: u16,
        above: bool,
    },
    Donchian {
        window: usize,
        above: bool,
    },
    ChannelEdge {
        window: usize,
        basis_points: u16,
        upper: bool,
    },
    RangeExpansion {
        window: usize,
        multiple_bps: u32,
    },
    UtcSession {
        start_hour: u8,
        end_hour: u8,
        weekdays: u8,
    },
    All(Vec<Rule>),
    Any(Vec<Rule>),
    HigherTimeframe {
        timeframe: Timeframe,
        rule: Box<Rule>,
    },
    MacdCross {
        fast: usize,
        slow: usize,
        signal_window: usize,
        above: bool,
    },
    BollingerCross {
        window: usize,
        multiple_bps: u32,
        upper: bool,
    },
    OrbLongBreakout {
        window_minutes: usize,
        session_hour: u8,
    },
    OrbShortBreakout {
        window_minutes: usize,
        session_hour: u8,
    },
}
impl Rule {
    fn validate_timeframes(&self, base: Timeframe) -> Result<()> {
        match self {
            Rule::HigherTimeframe { timeframe, rule } => {
                if timeframe.millis() <= base.millis() {
                    return Err("confirmation timeframe must strictly increase".into());
                }
                rule.validate_timeframes(*timeframe)
            }
            Rule::All(rules) | Rule::Any(rules) => {
                for rule in rules {
                    rule.validate_timeframes(base)?;
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }
    pub fn canonical(&self) -> Result<Self> {
        fn normalize(rule: &Rule, depth: usize, nodes: &mut usize) -> Result<Rule> {
            *nodes += 1;
            if depth > 4 || *nodes > 32 {
                return Err("rule complexity exceeds budget".into());
            }
            match rule {
                Rule::HigherTimeframe { timeframe, rule } => Ok(Rule::HigherTimeframe {
                    timeframe: *timeframe,
                    rule: Box::new(normalize(rule, depth + 1, nodes)?),
                }),
                Rule::All(items) | Rule::Any(items) => {
                    if items.is_empty() || items.len() > 8 {
                        return Err("Boolean arity out of bounds".into());
                    }
                    let is_all = matches!(rule, Rule::All(_));
                    let mut v = Vec::new();
                    for item in items {
                        let child = normalize(item, depth + 1, nodes)?;
                        match child {
                            Rule::All(children) if is_all => v.extend(children),
                            Rule::Any(children) if !is_all => v.extend(children),
                            x => v.push(x),
                        }
                    }
                    v.sort();
                    v.dedup();
                    if v.len() > 8 {
                        return Err("normalized Boolean arity out of bounds".into());
                    }
                    if is_all {
                        for item in &v {
                            let opposite = match item {
                                Rule::AboveMean { window } => {
                                    Some(Rule::BelowMean { window: *window })
                                }
                                Rule::Rising { lookback } => Some(Rule::Falling {
                                    lookback: *lookback,
                                }),
                                _ => None,
                            };
                            if opposite.is_some_and(|x| v.binary_search(&x).is_ok()) {
                                return Err("contradictory conjunctive rule".into());
                            }
                        }
                    }
                    if v.len() == 1 {
                        return Ok(v.remove(0));
                    }
                    Ok(if is_all { Rule::All(v) } else { Rule::Any(v) })
                }
                Rule::AboveMean { window } | Rule::BelowMean { window } => {
                    if !(2..=100_000).contains(window) {
                        return Err("invalid mean lookback".into());
                    }
                    Ok(rule.clone())
                }
                Rule::Rising { lookback } | Rule::Falling { lookback } => {
                    if !(1..=100_000).contains(lookback) {
                        return Err("invalid momentum lookback".into());
                    }
                    Ok(rule.clone())
                }
                Rule::MacdCross {
                    fast,
                    slow,
                    signal_window,
                    ..
                } => {
                    if *fast < 2
                        || slow <= fast
                        || *slow > 100_000
                        || !(2..=100_000).contains(signal_window)
                    {
                        return Err("invalid MACD windows".into());
                    }
                    Ok(rule.clone())
                }
                Rule::BollingerCross {
                    window,
                    multiple_bps,
                    ..
                } => {
                    if !(2..=100_000).contains(window) || !(1..=100_000).contains(multiple_bps) {
                        return Err("invalid Bollinger parameters".into());
                    }
                    Ok(rule.clone())
                }
                Rule::MeanTrend { fast, slow, .. } => {
                    if *fast < 2 || slow <= fast || *slow > 100_000 {
                        return Err("invalid mean trend windows".into());
                    }
                    Ok(rule.clone())
                }
                Rule::CrossMean { window, .. } | Rule::Donchian { window, .. } => {
                    if !(2..=100_000).contains(window) {
                        return Err("invalid prior lookback".into());
                    }
                    Ok(rule.clone())
                }
                Rule::RsiThreshold {
                    window,
                    basis_points,
                    ..
                }
                | Rule::RsiCross {
                    window,
                    basis_points,
                    ..
                }
                | Rule::ChannelEdge {
                    window,
                    basis_points,
                    ..
                } => {
                    if !(2..=100_000).contains(window) || *basis_points > 10000 {
                        return Err("invalid indicator window/threshold".into());
                    }
                    Ok(rule.clone())
                }
                Rule::RangeExpansion {
                    window,
                    multiple_bps,
                } => {
                    if !(2..=100_000).contains(window) || !(1..=100000).contains(multiple_bps) {
                        return Err("invalid volatility rule".into());
                    }
                    Ok(rule.clone())
                }
                Rule::UtcSession {
                    start_hour,
                    end_hour,
                    weekdays,
                } => {
                    if *start_hour >= 24
                        || *end_hour > 24
                        || start_hour == end_hour
                        || *weekdays == 0
                        || *weekdays > 127
                    {
                        return Err("invalid UTC session mask".into());
                    }
                    Ok(rule.clone())
                }
                Rule::OrbLongBreakout {
                    window_minutes,
                    session_hour,
                }
                | Rule::OrbShortBreakout {
                    window_minutes,
                    session_hour,
                } => {
                    if !(1..=1000).contains(window_minutes) || *session_hour >= 24 {
                        return Err("invalid ORB parameters".into());
                    }
                    Ok(rule.clone())
                }
            }
        }
        normalize(self, 0, &mut 0)
    }
    /// Returns mutable access to the session_hour field if this rule is an
    /// OrbLongBreakout or OrbShortBreakout, None otherwise.
    pub fn orb_session_mut(&mut self) -> Option<&mut u8> {
        match self {
            Rule::OrbLongBreakout { session_hour, .. } => Some(session_hour),
            Rule::OrbShortBreakout { session_hour, .. } => Some(session_hour),
            _ => None,
        }
    }
}
/// Relative to the publication event's effective executable entry side.
/// Only stop-market resting orders exist; limit orders were removed (owner
/// directive 2026-11-22: market orders only).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum EntryPlan {
    StopMarket {
        offset_ticks: i64,
        ttl_ms: i64,
        cancel_on_signal_false: bool,
    },
}
impl EntryPlan {
    pub fn parameters(&self) -> (i64, i64, bool) {
        match *self {
            Self::StopMarket {
                offset_ticks,
                ttl_ms,
                cancel_on_signal_false,
            } => (offset_ticks, ttl_ms, cancel_on_signal_false),
        }
    }
    fn validate(&self) -> Result<()> {
        let (offset, ttl, _) = self.parameters();
        if !(1..=1_000_000).contains(&offset) || !(1..=crate::contracts::MAX_HOLD_MS).contains(&ttl)
        {
            return Err("entry offset/expiry outside grammar budget".into());
        }
        Ok(())
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Strategy {
    pub timeframe: Timeframe,
    pub side: Side,
    /// Long-side rule: fires when the market is bullish per this strategy's
    /// analysis. The same strategy identity carries both directions.
    pub long_rule: Rule,
    /// Short-side rule: fires when the market is bearish per this strategy's
    /// analysis. A single identity, two rule sets, per-candle direction
    /// selection (LONG / SHORT / SKIP — never permanently one side).
    pub short_rule: Rule,
    pub stop_ticks: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entry: Option<EntryPlan>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop_policy: Option<crate::stops::Policy>,
}
impl Strategy {
    /// Legacy accessor: returns the long rule. Deprecated — new code should
    /// use long_rule and short_rule directly.
    pub fn rule(&self) -> &Rule {
        &self.long_rule
    }

    /// Per-candle direction for this strategy: the long rule is evaluated when
    /// `side == Long`, the short rule when `side == Short`. A legacy config that
    /// folded its single `rule` into both directions is therefore equivalent to
    /// the v1 behaviour at any candle, while current two-rule configs keep their
    /// explicit asymmetry. Returns `Skip` when the rule does not fire.
    pub fn direction_at(&self, mask: &DirectionMask, candle_i: usize) -> Direction {
        mask.decision(candle_i)
    }

    pub fn canonical(&self) -> Result<Self> {
        self.long_rule.validate_timeframes(self.timeframe)?;
        self.short_rule.validate_timeframes(self.timeframe)?;
        if let Some(plan) = &self.entry {
            plan.validate()?;
        }
        if let Some(policy) = &self.stop_policy {
            policy.validate()?;
        }
        if self.stop_ticks <= 0 || self.stop_ticks > 1_000_000 {
            return Err("stop distance out of bounds".into());
        }
        // Canonical: long_rule and short_rule are both normalized; the
        // legacy rule/side fields are not part of identity (they are derived
        // from the rule sets for backward compat only).
        let long = self.long_rule.canonical()?;
        let short = self.short_rule.canonical()?;
        Ok(Self {
            long_rule: long,
            short_rule: short,
            ..self.clone()
        })
    }

    pub fn identity(&self) -> Result<String> {
        hash(&("strategy-v1", self.canonical()?))
    }

    /// Build a per-candle direction mask from this strategy's two rule sets.
    pub fn direction_mask(
        &self,
        features: &mut Features,
    ) -> Result<crate::indicators::DirectionMask> {
        let long = features.signal(&self.long_rule)?;
        let short = features.signal(&self.short_rule)?;
        if long.len() != short.len() {
            return Err("long and short signals differ in length".into());
        }
        Ok(crate::indicators::DirectionMask {
            long: long.clone(),
            short: short.clone(),
            len: long.len(),
        })
    }
}
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Feature {
    Mean(usize),
    Rsi(usize),
    PriorHigh(usize),
    PriorLow(usize),
    TrueRange,
    PriorRangeMean(usize),
    MacdSign(usize, usize, usize),
    Band(usize, u32, bool),
    SessionOpenHigh(usize, u8),
    SessionOpenLow(usize, u8),
}
/// Caches share indicator arrays across an entire candidate batch. Limits count retained cells.
pub struct Features<'a> {
    candles: &'a [Candle],
    context: Option<(&'a crate::data::Dataset, Timeframe)>,
    frame_context: Option<(&'a BTreeMap<Timeframe, Vec<Candle>>, Timeframe)>,
    close: Vec<i64>,
    cache: BTreeMap<Feature, Vec<Option<i64>>>,
    signals: BTreeMap<Rule, SparseMask>,
    max_cells: usize,
    pub cache_hits: usize,
    pub feature_builds: usize,
    pub economic_calendar: Option<&'a crate::economic_calendar::EconomicCalendar>,
}
impl<'a> Features<'a> {
    pub fn new(candles: &'a [Candle], max_cells: usize) -> Result<Self> {
        if candles.iter().any(|c| {
            c.bid.low <= 0
                || c.bid.low > c.bid.open
                || c.bid.low > c.bid.close
                || c.bid.high < c.bid.open
                || c.bid.high < c.bid.close
        }) {
            return Err("invalid signal candle OHLC".into());
        }
        if candles.len() > max_cells {
            return Err("feature budget exceeded".into());
        }
        Ok(Self {
            candles,
            context: None,
            frame_context: None,
            close: candles.iter().map(|c| c.bid.close).collect(),
            cache: BTreeMap::new(),
            signals: BTreeMap::new(),
            max_cells,
            cache_hits: 0,
            feature_builds: 0,
            economic_calendar: None,
        })
    }
    pub fn with_context(
        candles: &'a [Candle],
        max_cells: usize,
        data: &'a crate::data::Dataset,
        timeframe: Timeframe,
    ) -> Result<Self> {
        let mut features = Self::new(candles, max_cells)?;
        features.context = Some((data, timeframe));
        Ok(features)
    }
    /// Attach an economic calendar derived from corpus gap data. The calendar
    /// enables [`Features::news_blackout_mask`] for high-impact market closure
    /// events. Pass `None` to operate without calendar filtering.
    pub fn with_economic_calendar(
        mut self,
        calendar: Option<&'a crate::economic_calendar::EconomicCalendar>,
    ) -> Self {
        self.economic_calendar = calendar;
        self
    }
    pub(crate) fn with_frames(
        candles: &'a [Candle],
        max_cells: usize,
        frames: &'a BTreeMap<Timeframe, Vec<Candle>>,
        timeframe: Timeframe,
    ) -> Result<Self> {
        let mut features = Self::new(candles, max_cells)?;
        features.frame_context = Some((frames, timeframe));
        Ok(features)
    }
    fn can_retain(&self, additional: usize) -> bool {
        (1 + self.cache.len() + self.signals.len() + additional).saturating_mul(self.close.len())
            <= self.max_cells
    }
    fn ensure(&mut self, key: Feature) -> Result<()> {
        if self.cache.contains_key(&key) {
            self.cache_hits += 1;
            return Ok(());
        }
        if !self.can_retain(1) {
            return Err("shared feature budget exceeded".into());
        }
        let values = match key {
            Feature::MacdSign(fast, slow, signal) => {
                crate::indicators::macd(&self.close, fast, slow, signal)?
                    .histogram
                    .into_iter()
                    .map(|v| {
                        v.map(|v| {
                            let rounded = v.round();
                            if rounded > 0.0 {
                                1
                            } else if rounded < 0.0 {
                                -1
                            } else {
                                0
                            }
                        })
                    })
                    .collect()
            }
            Feature::Band(window, multiple, upper) => {
                crate::indicators::bollinger(&self.close, window, multiple)?
                    .into_iter()
                    .map(|v| v.map(|v| if upper { v.upper } else { v.lower }))
                    .collect()
            }
            Feature::Mean(w) => sma(&self.close, w)?,
            Feature::Rsi(w) => crate::indicators::rsi(&self.close, w)?
                .into_iter()
                .map(|v| v.map(|v| (v * 100.0).round() as i64))
                .collect(),
            Feature::PriorHigh(w) | Feature::PriorLow(w) => {
                let high: Vec<_> = self.candles.iter().map(|c| c.bid.high).collect();
                let low: Vec<_> = self.candles.iter().map(|c| c.bid.low).collect();
                let (upper, lower) = crate::indicators::prior_extrema(&high, &low, w)?;
                if matches!(key, Feature::PriorHigh(_)) {
                    upper
                } else {
                    lower
                }
            }
            Feature::TrueRange => self
                .candles
                .iter()
                .enumerate()
                .map(|(i, c)| {
                    let mut tr = c.bid.high - c.bid.low;
                    if i > 0 {
                        tr = tr
                            .max((c.bid.high - self.close[i - 1]).abs())
                            .max((c.bid.low - self.close[i - 1]).abs());
                    }
                    Some(tr)
                })
                .collect(),
            Feature::PriorRangeMean(w) => {
                self.ensure(Feature::TrueRange)?;
                if !self.can_retain(1) {
                    return Err("shared feature budget exceeded".into());
                }
                let tr: Vec<_> = self.cache[&Feature::TrueRange]
                    .iter()
                    .map(|v| v.unwrap())
                    .collect();
                let current = sma(&tr, w)?;
                (0..current.len())
                    .map(|i| if i == 0 { None } else { current[i - 1] })
                    .collect()
            }
            Feature::SessionOpenHigh(window_minutes, session_hour)
            | Feature::SessionOpenLow(window_minutes, session_hour) => {
                let is_high = matches!(key, Feature::SessionOpenHigh(_, _));
                let window_ms = (window_minutes as i64)
                    .checked_mul(60_000)
                    .ok_or("session opening window overflow")?;
                if window_ms < 0 {
                    return Err("negative session opening window".into());
                }
                let hour = (session_hour as i64).min(23);
                let mut values: Vec<Option<i64>> = vec![None; self.candles.len()];
                // A session starts at `hour:00` UTC on a date and runs overnight:
                // candles before that hour belong to the previous date's session.
                // The session key is therefore the most recent session start at or
                // before the candle, never "the hour changed".
                let mut session_start: Option<i64> = None;
                let mut range_high: Option<i64> = None;
                let mut range_low: Option<i64> = None;
                let mut in_window_candles = 0_usize;
                let mut published = false;
                for (i, c) in self.candles.iter().enumerate() {
                    let day_start = c
                        .start_ms
                        .div_euclid(86_400_000)
                        .checked_mul(86_400_000)
                        .ok_or("session day overflow")?;
                    let candidate = day_start + hour * 3_600_000;
                    let this_session = if candidate <= c.start_ms {
                        candidate
                    } else {
                        candidate - 86_400_000
                    };
                    if session_start != Some(this_session) {
                        session_start = Some(this_session);
                        range_high = None;
                        range_low = None;
                        in_window_candles = 0;
                        published = false;
                    }
                    let session_end = this_session + window_ms;
                    // Accumulate only strictly inside the opening window and only
                    // until the range is frozen; later candles never rewrite it.
                    if !published && c.start_ms >= this_session && c.start_ms < session_end {
                        range_high = Some(range_high.map_or(c.bid.high, |h| h.max(c.bid.high)));
                        range_low = Some(range_low.map_or(c.bid.low, |l| l.min(c.bid.low)));
                        in_window_candles = in_window_candles.saturating_add(1);
                    }
                    // Causal publication: the completed range is knowable only at
                    // the first candle published at/after the window boundary.
                    if !published && in_window_candles > 0 && c.available_ms >= session_end {
                        published = true;
                    }
                    if published {
                        values[i] = if is_high { range_high } else { range_low };
                    }
                }
                values
            }
        };
        self.cache.insert(key, values);
        self.feature_builds += 1;
        Ok(())
    }
    /// Dense shared mask for callers that need the original representation.
    pub fn signal(&mut self, rule: &Rule) -> Result<Mask> {
        self.signal_sparse(rule)?.to_mask()
    }
    /// Density-adaptive cached mask; the shared cache retains sparse backing.
    pub fn signal_sparse(&mut self, rule: &Rule) -> Result<SparseMask> {
        let canonical = rule.canonical()?;
        if !self.signals.contains_key(&canonical) {
            fn collect(rule: &Rule, out: &mut BTreeSet<Feature>) {
                match rule {
                    Rule::AboveMean { window }
                    | Rule::BelowMean { window }
                    | Rule::CrossMean { window, .. } => {
                        out.insert(Feature::Mean(*window));
                    }
                    Rule::MacdCross {
                        fast,
                        slow,
                        signal_window,
                        ..
                    } => {
                        out.insert(Feature::MacdSign(*fast, *slow, *signal_window));
                    }
                    Rule::BollingerCross {
                        window,
                        multiple_bps,
                        upper,
                    } => {
                        out.insert(Feature::Band(*window, *multiple_bps, *upper));
                    }
                    Rule::MeanTrend { fast, slow, .. } => {
                        out.insert(Feature::Mean(*fast));
                        out.insert(Feature::Mean(*slow));
                    }
                    Rule::RsiThreshold { window, .. } | Rule::RsiCross { window, .. } => {
                        out.insert(Feature::Rsi(*window));
                    }
                    Rule::Donchian { window, above } => {
                        out.insert(if *above {
                            Feature::PriorHigh(*window)
                        } else {
                            Feature::PriorLow(*window)
                        });
                    }
                    Rule::ChannelEdge { window, .. } => {
                        out.insert(Feature::PriorHigh(*window));
                        out.insert(Feature::PriorLow(*window));
                    }
                    Rule::RangeExpansion { window, .. } => {
                        out.insert(Feature::TrueRange);
                        out.insert(Feature::PriorRangeMean(*window));
                    }
                    Rule::OrbLongBreakout {
                        window_minutes,
                        session_hour,
                    }
                    | Rule::OrbShortBreakout {
                        window_minutes,
                        session_hour,
                    } => {
                        out.insert(Feature::SessionOpenHigh(*window_minutes, *session_hour));
                        out.insert(Feature::SessionOpenLow(*window_minutes, *session_hour));
                    }
                    Rule::All(v) | Rule::Any(v) => {
                        for r in v {
                            collect(r, out);
                        }
                    }
                    _ => {}
                }
            }
            let mut required = BTreeSet::new();
            collect(&canonical, &mut required);
            if (1 + required.len()).saturating_mul(self.close.len()) >= self.max_cells {
                return Err("rule requires more feature cells than budget".into());
            }
            let missing = required
                .iter()
                .filter(|k| !self.cache.contains_key(*k))
                .count();
            if !self.can_retain(missing) {
                self.signals.clear();
            }
            while !self.can_retain(missing) {
                let victim = self
                    .cache
                    .keys()
                    .find(|k| !required.contains(*k))
                    .cloned()
                    .ok_or("feature budget exhausted")?;
                self.cache.remove(&victim);
            }
            for key in required {
                self.ensure(key)?;
            }
        }
        self.evaluate(&canonical)
    }

    /// Returns a mask where `true` means the candle is NOT near a high-impact
    /// economic news event for its instrument.
    ///
    /// Unavailable calendar data is an explicit error: the absence of an approved
    /// calendar never certifies safety, and a missing frame context never falls
    /// back to an empty symbol.
    pub fn news_blackout_mask(&self, window_minutes: i64) -> Result<SparseMask> {
        let window_ms = window_minutes
            .checked_mul(60_000)
            .ok_or("news blackout window overflow")?;
        if window_ms < 0 {
            return Err("negative news blackout window".into());
        }
        let calendar = self
            .economic_calendar
            .ok_or("economic calendar unavailable; news blackout cannot certify safety")?;
        let instrument = self
            .context
            .map(|(d, _)| d.profile.symbol.as_str())
            .ok_or("news blackout requires an instrument dataset context")?;
        let mut bools = Vec::with_capacity(self.close.len());
        for candle in self.candles.iter() {
            // Causal: a candle may only reference events knowable when it was
            // published, and the blackout is evaluated per candle publication.
            let safe = calendar
                .high_impact_near(instrument, candle.available_ms, window_ms)?
                .is_none();
            bools.push(safe);
        }
        Ok(SparseMask::from_bools(bools))
    }

    fn evaluate(&mut self, rule: &Rule) -> Result<SparseMask> {
        if let Some(mask) = self.signals.get(rule) {
            self.cache_hits += 1;
            return Ok(mask.clone());
        }
        let result = match rule {
            Rule::MacdCross {
                fast,
                slow,
                signal_window,
                above,
            } => {
                let key = Feature::MacdSign(*fast, *slow, *signal_window);
                self.ensure(key.clone())?;
                let values = &self.cache[&key];
                SparseMask::from_bools((0..values.len()).map(|i|i>0 && matches!((values[i],values[i-1]),(Some(a),Some(b)) if if *above {a>0 && b<=0}else{a<0 && b>=0})))
            }
            Rule::BollingerCross {
                window,
                multiple_bps,
                upper,
            } => {
                let key = Feature::Band(*window, *multiple_bps, *upper);
                self.ensure(key.clone())?;
                let bands = &self.cache[&key];
                SparseMask::from_bools((0..bands.len()).map(|i|i>0 && matches!((bands[i],bands[i-1]),(Some(a),Some(b)) if if *upper {self.close[i]>a && self.close[i-1]<=b}else{self.close[i]<a && self.close[i-1]>=b})))
            }
            Rule::HigherTimeframe { timeframe, rule } => {
                let base = self
                    .context
                    .map(|(_, tf)| tf)
                    .or_else(|| self.frame_context.map(|(_, tf)| tf))
                    .ok_or("higher-timeframe signals require dataset context")?;
                if timeframe.millis() <= base.millis() {
                    return Err("confirmation timeframe must strictly increase".into());
                }
                let used =
                    (1 + self.cache.len() + self.signals.len()).saturating_mul(self.close.len());
                let remaining = self.max_cells.saturating_sub(used);
                let mut higher = if let Some((data, _)) = self.context {
                    crate::candles::build(data, *timeframe)?
                } else {
                    self.frame_context
                        .ok_or("frame context missing")?
                        .0
                        .get(timeframe)
                        .ok_or("required higher frame missing")?
                        .clone()
                };
                let visible = self.candles.last().map_or(0, |last| {
                    higher.partition_point(|h| {
                        (h.available_ms, h.publication_sequence)
                            <= (last.available_ms, last.publication_sequence)
                    })
                });
                higher.truncate(visible);
                let mut features = if let Some((data, _)) = self.context {
                    Features::with_context(&higher, remaining, data, *timeframe)?
                } else {
                    Features::with_frames(
                        &higher,
                        remaining,
                        self.frame_context.ok_or("frame context missing")?.0,
                        *timeframe,
                    )?
                };
                let mask = features.signal_sparse(rule)?;
                SparseMask::from_bools(self.candles.iter().map(|c| {
                    let n = higher.partition_point(|h| {
                        (h.available_ms, h.publication_sequence)
                            <= (c.available_ms, c.publication_sequence)
                    });
                    n.checked_sub(1).is_some_and(|i| mask.get(i))
                }))
            }
            Rule::AboveMean { window } | Rule::BelowMean { window } => {
                self.ensure(Feature::Mean(*window))?;
                let above = matches!(rule, Rule::AboveMean { .. });
                SparseMask::from_bools(
                    self.close
                        .iter()
                        .zip(&self.cache[&Feature::Mean(*window)])
                        .map(|(v, a)| a.is_some_and(|a| if above { *v > a } else { *v < a })),
                )
            }
            Rule::Rising { lookback } | Rule::Falling { lookback } => {
                let rising = matches!(rule, Rule::Rising { .. });
                SparseMask::from_bools(self.close.iter().enumerate().map(|(i, v)| {
                    i >= *lookback
                        && if rising {
                            *v > self.close[i - lookback]
                        } else {
                            *v < self.close[i - lookback]
                        }
                }))
            }
            Rule::MeanTrend { fast, slow, above } => {
                self.ensure(Feature::Mean(*fast))?;
                self.ensure(Feature::Mean(*slow))?;
                SparseMask::from_bools(
                    self.cache[&Feature::Mean(*fast)]
                        .iter()
                        .zip(&self.cache[&Feature::Mean(*slow)])
                        .map(
                            |(a, b)| matches!((a,b),(Some(a),Some(b)) if if *above {a>b}else{a<b}),
                        ),
                )
            }
            Rule::CrossMean { window, above } => {
                self.ensure(Feature::Mean(*window))?;
                let avg = &self.cache[&Feature::Mean(*window)];
                SparseMask::from_bools((0..self.close.len()).map(|i| i>0 && matches!((avg[i-1],avg[i]),(Some(prev),Some(now)) if if *above {self.close[i-1]<=prev && self.close[i]>now}else{self.close[i-1]>=prev && self.close[i]<now})))
            }
            Rule::RsiThreshold {
                window,
                basis_points,
                above,
            }
            | Rule::RsiCross {
                window,
                basis_points,
                above,
            } => {
                self.ensure(Feature::Rsi(*window))?;
                let values = &self.cache[&Feature::Rsi(*window)];
                let threshold = i64::from(*basis_points);
                let cross = matches!(rule, Rule::RsiCross { .. });
                SparseMask::from_bools((0..values.len()).map(|i| {
                    values[i].is_some_and(|v| if *above { v > threshold } else { v < threshold })
                        && (!cross
                            || i > 0
                                && values[i - 1].is_some_and(|v| {
                                    if *above {
                                        v <= threshold
                                    } else {
                                        v >= threshold
                                    }
                                }))
                }))
            }
            Rule::Donchian { window, above } => {
                let key = if *above {
                    Feature::PriorHigh(*window)
                } else {
                    Feature::PriorLow(*window)
                };
                self.ensure(key.clone())?;
                SparseMask::from_bools(
                    self.close
                        .iter()
                        .zip(&self.cache[&key])
                        .map(|(v, a)| a.is_some_and(|a| if *above { *v > a } else { *v < a })),
                )
            }
            Rule::ChannelEdge {
                window,
                basis_points,
                upper,
            } => {
                self.ensure(Feature::PriorHigh(*window))?;
                self.ensure(Feature::PriorLow(*window))?;
                let high = &self.cache[&Feature::PriorHigh(*window)];
                let low = &self.cache[&Feature::PriorLow(*window)];
                SparseMask::from_bools((0..self.close.len()).map(|i|matches!((high[i],low[i]),(Some(h),Some(l)) if h>l && self.close[i]>=l && self.close[i]<=h && if *upper {i128::from(h-self.close[i])*10000<=i128::from(h-l)*i128::from(*basis_points)}else{i128::from(self.close[i]-l)*10000<=i128::from(h-l)*i128::from(*basis_points)})))
            }
            Rule::RangeExpansion {
                window,
                multiple_bps,
            } => {
                self.ensure(Feature::TrueRange)?;
                self.ensure(Feature::PriorRangeMean(*window))?;
                SparseMask::from_bools(self.cache[&Feature::TrueRange].iter().zip(&self.cache[&Feature::PriorRangeMean(*window)]).map(|(now,prev)|matches!((now,prev),(Some(a),Some(b)) if *b>0 && i128::from(*a)*10000>=i128::from(*b)*i128::from(*multiple_bps))))
            }
            Rule::UtcSession {
                start_hour,
                end_hour,
                weekdays,
            } => {
                use chrono::{Datelike, Timelike};
                SparseMask::from_bools(self.candles.iter().map(|c| {
                    chrono::DateTime::from_timestamp_millis(c.available_ms).is_some_and(|t| {
                        let hour = t.hour() as u8;
                        let session = if start_hour < end_hour {
                            hour >= *start_hour && hour < *end_hour
                        } else {
                            hour >= *start_hour || hour < *end_hour
                        };
                        session && weekdays & (1 << t.weekday().num_days_from_monday()) != 0
                    })
                }))
            }
            Rule::OrbLongBreakout {
                window_minutes,
                session_hour,
            } => {
                let high_key = Feature::SessionOpenHigh(*window_minutes, *session_hour);
                self.ensure(high_key.clone())?;
                let highs = &self.cache[&high_key];
                SparseMask::from_bools(
                    (0..self.close.len()).map(|i| highs[i].is_some_and(|h| self.close[i] > h)),
                )
            }
            Rule::OrbShortBreakout {
                window_minutes,
                session_hour,
            } => {
                let low_key = Feature::SessionOpenLow(*window_minutes, *session_hour);
                self.ensure(low_key.clone())?;
                let lows = &self.cache[&low_key];
                SparseMask::from_bools(
                    (0..self.close.len()).map(|i| lows[i].is_some_and(|l| self.close[i] < l)),
                )
            }
            Rule::All(rules) | Rule::Any(rules) => {
                let mut acc = self.evaluate(&rules[0])?;
                for r in &rules[1..] {
                    acc = acc.combine(&self.evaluate(r)?, matches!(rule, Rule::All(_)))?;
                }
                acc
            }
        };
        if self.can_retain(1) {
            self.signals.insert(rule.clone(), result.clone());
        }
        Ok(result)
    }
}
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Family {
    /// Opening Range Breakout: session opening range (first window after open) is
    /// frozen causally, then a long entry fires on a break above the range high.
    OpeningRangeBreakout,
    /// Previous-Day High/Low Breakout: long entry on a break above the previous
    /// session-day's high.
    PreviousDayHighLowBreakout,
    /// Previous-Day Liquidity Sweep: price sweeps below the previous day's low
    /// (taking out resting liquidity) then reverses, confirmed by RSI crossing
    /// back above an oversold threshold.
    PreviousDayLiquiditySweep,
    /// Daily Pivot Reversal: long entry at the previous day's support/pivot (lower
    /// channel edge), expecting a mean-reversion bounce.
    DailyPivotReversal,
    /// EMA Pullback Continuation: price above the slow EMA (uptrend context) and
    /// crossing back above the fast EMA after a pullback.
    EmaPullbackContinuation,
    /// RSI Momentum: RSI above a bullish threshold, trend-following momentum.
    RsiMomentum,
    /// Bollinger Band Reversion: price at the lower Bollinger band edge, expecting
    /// a mean-reversion bounce.
    BollingerBandReversion,
    /// ATR Expansion: true range expands beyond a multiple of its recent average
    /// (volatility expansion).
    AtrExpansion,
    /// Cross-Pair Divergence: price makes a new low while momentum (RSI) crosses
    /// back up - a bullish divergence approximation using single-pair primitives.
    CrossPairDivergence,
    /// First-Hour Momentum: price inside the first session hour and rising through
    /// it.
    FirstHourMomentum,
}
impl Family {
    pub const ALL: [Self; 10] = [
        Self::OpeningRangeBreakout,
        Self::PreviousDayHighLowBreakout,
        Self::PreviousDayLiquiditySweep,
        Self::DailyPivotReversal,
        Self::EmaPullbackContinuation,
        Self::RsiMomentum,
        Self::BollingerBandReversion,
        Self::AtrExpansion,
        Self::CrossPairDivergence,
        Self::FirstHourMomentum,
    ];
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Candidate {
    pub family: Family,
    pub strategy: Strategy,
}
/// Family metadata is not part of effective concept identity. Templates are bounded typed rules.
/// Exactly ten fixed-daily-checkpoint research families. One canonical,
/// reproducible configuration per family. Replaces the broad Cartesian-product
/// enumerator (timeframes × sides × windows × stop_ticks × families) that
/// generated unbounded parameter sweeps. Each checkpoint is a fixed reference
/// point, not a search dimension.
/// One checkpoint per family: a bidirectional strategy identity whose two
/// rule sets can independently select LONG, SHORT, or SKIP at every
/// completed candle. Short variants flip direction-specific rule fields:
///   Donchian above−>below, ChannelEdge upper⇄lower, RsiCross above⇄below,
///   RsiThreshold above⇄below, BollingerCross upper⇄lower,
///   AboveMean−>BelowMean, CrossMean above⇄below, Rising⇄Falling,
///   OrbLongBreakout⇄OrbShortBreakout.
/// UtcSession, RangeExpansion, and All/Any containers are unchanged.
fn checkpoint(family: Family) -> Candidate {
    let (long, short, stop_ticks, timeframe) = match family {
        Family::OpeningRangeBreakout => (
            Rule::OrbLongBreakout {
                window_minutes: 30,
                session_hour: 7,
            },
            Rule::OrbShortBreakout {
                window_minutes: 30,
                session_hour: 7,
            },
            150,
            Timeframe::M1,
        ),
        Family::PreviousDayHighLowBreakout => (
            Rule::Donchian {
                window: 20,
                above: true,
            },
            Rule::Donchian {
                window: 20,
                above: false,
            },
            150,
            Timeframe::M1,
        ),
        Family::PreviousDayLiquiditySweep => (
            Rule::All(vec![
                Rule::ChannelEdge {
                    window: 20,
                    basis_points: 2000,
                    upper: false,
                },
                Rule::RsiCross {
                    window: 20,
                    basis_points: 3000,
                    above: true,
                },
            ]),
            Rule::All(vec![
                Rule::ChannelEdge {
                    window: 20,
                    basis_points: 2000,
                    upper: true,
                },
                Rule::RsiCross {
                    window: 20,
                    basis_points: 3000,
                    above: false,
                },
            ]),
            150,
            Timeframe::M1,
        ),
        Family::DailyPivotReversal => (
            Rule::All(vec![
                Rule::ChannelEdge {
                    window: 50,
                    basis_points: 2000,
                    upper: false,
                },
                Rule::RsiCross {
                    window: 20,
                    basis_points: 3000,
                    above: true,
                },
            ]),
            Rule::All(vec![
                Rule::ChannelEdge {
                    window: 50,
                    basis_points: 2000,
                    upper: true,
                },
                Rule::RsiCross {
                    window: 20,
                    basis_points: 3000,
                    above: false,
                },
            ]),
            150,
            Timeframe::M1,
        ),
        Family::EmaPullbackContinuation => (
            Rule::All(vec![
                Rule::AboveMean { window: 50 },
                Rule::CrossMean {
                    window: 20,
                    above: true,
                },
            ]),
            Rule::All(vec![
                Rule::BelowMean { window: 50 },
                Rule::CrossMean {
                    window: 20,
                    above: false,
                },
            ]),
            150,
            Timeframe::M1,
        ),
        Family::RsiMomentum => (
            Rule::RsiThreshold {
                window: 20,
                basis_points: 5500,
                above: true,
            },
            Rule::RsiThreshold {
                window: 20,
                basis_points: 5500,
                above: false,
            },
            150,
            Timeframe::M1,
        ),
        Family::BollingerBandReversion => (
            Rule::BollingerCross {
                window: 20,
                multiple_bps: 200,
                upper: false,
            },
            Rule::BollingerCross {
                window: 20,
                multiple_bps: 200,
                upper: true,
            },
            150,
            Timeframe::M1,
        ),
        Family::AtrExpansion => (
            Rule::All(vec![
                Rule::RangeExpansion {
                    window: 20,
                    multiple_bps: 15000,
                },
                Rule::Rising { lookback: 1 },
            ]),
            Rule::All(vec![
                Rule::RangeExpansion {
                    window: 20,
                    multiple_bps: 15000,
                },
                Rule::Falling { lookback: 1 },
            ]),
            150,
            Timeframe::M1,
        ),
        Family::CrossPairDivergence => (
            Rule::All(vec![
                Rule::RsiThreshold {
                    window: 20,
                    basis_points: 4500,
                    above: true,
                },
                Rule::Rising { lookback: 20 },
            ]),
            Rule::All(vec![
                Rule::RsiThreshold {
                    window: 20,
                    basis_points: 4500,
                    above: false,
                },
                Rule::Falling { lookback: 20 },
            ]),
            150,
            Timeframe::M1,
        ),
        Family::FirstHourMomentum => (
            Rule::All(vec![
                Rule::UtcSession {
                    start_hour: 7,
                    end_hour: 8,
                    weekdays: 31,
                },
                Rule::Rising { lookback: 20 },
            ]),
            Rule::All(vec![
                Rule::UtcSession {
                    start_hour: 7,
                    end_hour: 8,
                    weekdays: 31,
                },
                Rule::Falling { lookback: 20 },
            ]),
            150,
            Timeframe::M1,
        ),
    };
    Candidate {
        family,
        strategy: Strategy {
            stop_policy: None,
            timeframe,
            long_rule: long,
            short_rule: short,
            stop_ticks,
            entry: None,
            side: Side::Long,
        },
    }
}

pub fn family_checkpoints() -> Vec<Candidate> {
    Family::ALL.iter().copied().map(checkpoint).collect()
}

/// Return the 10 fixed base strategy templates (one per family).
/// Backward-compatible: tests and the CLI `generate` command use this.
pub fn generate() -> Vec<Strategy> {
    family_checkpoints()
        .into_iter()
        .map(|c| c.strategy)
        .collect()
}

/// Generate a variant grid from each of the 10 base strategy templates.
///
/// For every base template we produce variants across:
///   • Timeframes: M1, M5, M15, M30, H1
///   • Stop distances: 100, 150, 200, 300 ticks
///   • Confirmation: none, MACD, BollingerCross
///   • Parameter windows: base, 0.5x, 2x (where the rule has a window)
///
/// Total: 10 × 5 × 4 × 3 × 3 = 1,800 variants.
pub fn generate_variants() -> Vec<Candidate> {
    let mut out: Vec<Candidate> = Vec::new();
    for base in family_checkpoints() {
        out.extend(variants_from_base(&base));
    }
    out
}

/// Return just the strategies from generate_variants() (for CLI / research).
pub fn generate_variant_strategies() -> Vec<Strategy> {
    generate_variants()
        .into_iter()
        .map(|c| c.strategy)
        .collect()
}

/// Expand one base Candidate into a grid of variant Candidates.
fn variants_from_base(base: &Candidate) -> Vec<Candidate> {
    let timeframes = [
        crate::candles::Timeframe::M1,
        crate::candles::Timeframe::M5,
        crate::candles::Timeframe::M15,
        crate::candles::Timeframe::M30,
        crate::candles::Timeframe::H1,
    ];
    let stop_ticks_list = [100i64, 150, 200, 300];
    let confirmations: Vec<Option<Rule>> = vec![
        None,
        Some(Rule::MacdCross { fast: 12, slow: 26, signal_window: 9, above: true }),
        Some(Rule::BollingerCross { window: 20, multiple_bps: 2000, upper: false }),
    ];

    let mut variants: Vec<Candidate> = Vec::new();

    for &tf in &timeframes {
        for &st in &stop_ticks_list {
            for conf in &confirmations {
                let mut s = base.strategy.clone();
                s.timeframe = tf;
                s.stop_ticks = st;
                s.entry = None;
                s.stop_policy = None;

                // Apply confirmation rule if present
                if let Some(extra) = conf {
                    s.long_rule = Rule::All(vec![s.long_rule.clone(), extra.clone()]);
                    s.short_rule = Rule::All(vec![s.short_rule.clone(), extra.clone()]);
                }

                // Parameter window variants: try base, half, double
                for window_scale in [0.5f64, 1.0, 2.0] {
                    let mut v = s.clone();
                    scale_windows(&mut v.long_rule, window_scale);
                    scale_windows(&mut v.short_rule, window_scale);
                    if v.canonical().is_ok() {
                        variants.push(Candidate {
                            family: base.family,
                            strategy: v,
                        });
                    }
                }
            }
        }
    }

    variants
}

/// Scale window/lookback/basis_points parameters by a factor, clamped to sane bounds.
fn scale_windows(rule: &mut Rule, scale: f64) {
    match rule {
        Rule::AboveMean { window }
        | Rule::BelowMean { window }
        | Rule::CrossMean { window, .. }
        | Rule::RsiThreshold { window, .. }
        | Rule::RsiCross { window, .. }
        | Rule::Donchian { window, .. }
        | Rule::ChannelEdge { window, .. }
        | Rule::RangeExpansion { window, .. }
        | Rule::BollingerCross { window, .. } => {
            *window = ((*window as f64) * scale).round() as usize;
            *window = (*window).max(2).min(500);
        }
        Rule::Rising { lookback } | Rule::Falling { lookback } => {
            if *lookback > 1 {
                *lookback = ((*lookback as f64) * scale).round() as usize;
                *lookback = (*lookback).max(2).min(50);
            }
        }
        Rule::MacdCross { fast, slow, signal_window, .. } => {
            *fast = ((*fast as f64) * scale).round() as usize;
            *slow = ((*slow as f64) * scale).round() as usize;
            *signal_window = ((*signal_window as f64) * scale).round() as usize;
            *fast = (*fast).max(2).min(200);
            *slow = (*slow).max(2).min(200);
            *signal_window = (*signal_window).max(2).min(200);
        }
        Rule::MeanTrend { fast, slow, .. } => {
            *fast = ((*fast as f64) * scale).round() as usize;
            *slow = ((*slow as f64) * scale).round() as usize;
            *fast = (*fast).max(2).min(200);
            *slow = (*slow).max(2).min(200);
        }
        Rule::HigherTimeframe { rule, .. } => scale_windows(rule, scale),
        Rule::All(v) | Rule::Any(v) => {
            for r in v {
                scale_windows(r, scale);
            }
        }
        _ => {}
    }
}

/// Return the count of variants that generate_variants() will produce.
pub fn variant_count() -> usize {
    let bases = family_checkpoints().len();
    let timeframes = 5usize;
    let stop_ticks = 4usize;
    let confirmations = 3usize;
    let window_scales = 3usize;
    bases * timeframes * stop_ticks * confirmations * window_scales
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScreenStatus {
    ProvenNoSignals,
    ProvenNoMarketEntry,
    ScreenUncertain,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Screen {
    pub version: String,
    pub status: ScreenStatus,
    pub signals: usize,
    pub requires_tick_verification: bool,
}
/// Initial conservative policy: never reject any candidate with signals.
/// Candle outcome estimation and audited failure bounds are pending.
pub fn screen(features: &mut Features, strategy: &Strategy) -> Result<Screen> {
    // v2 strategies carry a long rule and a short rule; screening only the
    // long rule undercounted short-side signals and could reject a strategy
    // whose v1/v2 direction lived only on the short side. Screen the union.
    let direction_mask = strategy.direction_mask(features)?;
    let signals = (0..direction_mask.len())
        .filter(|&i| {
            matches!(
                direction_mask.decision(i),
                Direction::Long | Direction::Short
            )
        })
        .count();
    Ok(Screen {
        version: "conservative-signals-v1".into(),
        status: if signals == 0 {
            ScreenStatus::ProvenNoSignals
        } else {
            ScreenStatus::ScreenUncertain
        },
        signals,
        requires_tick_verification: signals > 0,
    })
}
