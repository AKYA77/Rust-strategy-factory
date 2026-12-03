//! Causal shared primitives. None means insufficient prior observations.
use crate::Result;
use serde::{Deserialize, Serialize};

pub fn sma(values: &[i64], window: usize) -> Result<Vec<Option<i64>>> {
    if window == 0 || window > 100_000 {
        return Err("lookback out of bounds".into());
    }
    let mut sum = 0_i128;
    let mut out = Vec::with_capacity(values.len());
    for (i, value) in values.iter().enumerate() {
        sum += i128::from(*value);
        if i >= window {
            sum -= i128::from(values[i - window]);
        }
        out.push(if i + 1 >= window {
            Some((sum / window as i128) as i64)
        } else {
            None
        });
    }
    Ok(out)
}
pub fn ema(values: &[i64], window: usize) -> Result<Vec<Option<f64>>> {
    let seed = sma(values, window)?;
    let alpha = 2.0 / (window + 1) as f64;
    let mut state = None;
    Ok(values
        .iter()
        .enumerate()
        .map(|(i, v)| {
            state = match state {
                Some(prev) => Some(alpha * *v as f64 + (1.0 - alpha) * prev),
                None => seed[i].map(|x| x as f64),
            };
            state
        })
        .collect())
}
pub fn rsi(values: &[i64], window: usize) -> Result<Vec<Option<f64>>> {
    if window == 0 || window > 100_000 {
        return Err("lookback out of bounds".into());
    }
    let mut gain = 0.0;
    let mut loss = 0.0;
    let mut out = vec![None; values.len()];
    for i in 1..values.len() {
        let diff = values[i] as f64 - values[i - 1] as f64;
        let up = diff.max(0.0);
        let down = (-diff).max(0.0);
        if i <= window {
            gain += up;
            loss += down;
        } else {
            gain = gain * (window - 1) as f64 / window as f64 + up;
            loss = loss * (window - 1) as f64 / window as f64 + down;
        }
        if i >= window {
            out[i] = Some(if loss == 0.0 {
                if gain == 0.0 { 50.0 } else { 100.0 }
            } else {
                100.0 - 100.0 / (1.0 + gain / loss)
            });
        }
    }
    Ok(out)
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mask {
    words: Vec<u64>,
    len: usize,
}
impl Mask {
    pub fn from_bools(values: impl IntoIterator<Item = bool>) -> Self {
        let mut words = Vec::new();
        let mut len: usize = 0;
        for b in values {
            if len.is_multiple_of(64) {
                words.push(0);
            }
            if b {
                words[len / 64] |= 1 << (len % 64);
            }
            len += 1;
        }
        Self { words, len }
    }
    /// Rebuild from dense words, validating length and padding.
    pub fn from_words(len: usize, words: Vec<u64>) -> Result<Self> {
        let mask = Self { words, len };
        mask.validate()?;
        Ok(mask)
    }
    /// Dense word backing; logical storage detail, not part of the public contract.
    pub fn words(&self) -> &[u64] {
        &self.words
    }
    pub fn len(&self) -> usize {
        self.len
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
    pub fn validate(&self) -> Result<()> {
        if self.words.len() != self.len.div_ceil(64) {
            return Err("invalid signal mask backing length".into());
        }
        let bits = self.len % 64;
        if bits > 0
            && self
                .words
                .last()
                .is_some_and(|word| word & (!0_u64 << bits) != 0)
        {
            return Err("nonzero signal mask padding".into());
        }
        Ok(())
    }
    pub fn matches_prefix(&self, other: &Self, count: usize) -> Result<bool> {
        self.validate()?;
        other.validate()?;
        if count > self.len || count > other.len {
            return Err("signal prefix exceeds mask length".into());
        }
        let words = count / 64;
        if self.words[..words] != other.words[..words] {
            return Ok(false);
        }
        let bits = count % 64;
        Ok(bits == 0 || (self.words[words] ^ other.words[words]) & ((1_u64 << bits) - 1) == 0)
    }
    pub fn count(&self) -> usize {
        self.words.iter().map(|w| w.count_ones() as usize).sum()
    }
    /// Ascending active indices without allocating an expanded signal vector.
    /// Validate serialized backing/padding before exposing word-level traversal.
    pub fn set_indices(&self) -> Result<impl Iterator<Item = usize> + '_> {
        self.set_indices_prefix(self.len)
    }
    /// Restrict traversal to a causal prefix, including a partial final word.
    pub fn set_indices_prefix(&self, count: usize) -> Result<impl Iterator<Item = usize> + '_> {
        self.validate()?;
        if count > self.len {
            return Err("sparse prefix exceeds mask length".into());
        }
        let words = count.div_ceil(64);
        let tail = count % 64;
        Ok(self.words[..words]
            .iter()
            .enumerate()
            .flat_map(move |(word, &bits)| {
                let mut remaining = bits;
                if word + 1 == words && tail != 0 {
                    remaining &= (1_u64 << tail) - 1;
                }
                std::iter::from_fn(move || {
                    if remaining == 0 {
                        return None;
                    }
                    let bit = remaining.trailing_zeros() as usize;
                    remaining &= remaining - 1;
                    Some(word * 64 + bit)
                })
            }))
    }
    pub fn get(&self, i: usize) -> bool {
        i < self.len
            && self
                .words
                .get(i / 64)
                .is_some_and(|word| word & (1 << (i % 64)) != 0)
    }
    pub fn combine(&self, other: &Self, and: bool) -> Result<Self> {
        self.validate()?;
        other.validate()?;
        if self.len != other.len {
            return Err("incompatible signal masks".into());
        }
        Ok(Self {
            words: self
                .words
                .iter()
                .zip(&other.words)
                .map(|(a, b)| if and { a & b } else { a | b })
                .collect(),
            len: self.len,
        })
    }
}

/// Prior-window extrema. Current values never enter their own breakout reference.
pub type OptionalSeries = Vec<Option<i64>>;
pub fn prior_extrema(
    high: &[i64],
    low: &[i64],
    window: usize,
) -> Result<(OptionalSeries, OptionalSeries)> {
    if high.len() != low.len() || !(1..=100_000).contains(&window) {
        return Err("invalid envelope inputs".into());
    }
    let mut maxima = std::collections::VecDeque::<usize>::new();
    let mut minima = std::collections::VecDeque::<usize>::new();
    let mut upper = vec![None; high.len()];
    let mut lower = vec![None; low.len()];
    for i in 0..high.len() {
        while maxima.front().is_some_and(|j| *j + window < i) {
            maxima.pop_front();
        }
        while minima.front().is_some_and(|j| *j + window < i) {
            minima.pop_front();
        }
        if i >= window {
            upper[i] = maxima.front().map(|j| high[*j]);
            lower[i] = minima.front().map(|j| low[*j]);
        }
        while maxima.back().is_some_and(|j| high[*j] <= high[i]) {
            maxima.pop_back();
        }
        while minima.back().is_some_and(|j| low[*j] >= low[i]) {
            minima.pop_back();
        }
        maxima.push_back(i);
        minima.push_back(i);
    }
    Ok((upper, lower))
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Macd {
    pub line: Vec<Option<f64>>,
    pub signal: Vec<Option<f64>>,
    pub histogram: Vec<Option<f64>>,
}
fn floating_ema(values: &[Option<f64>], window: usize) -> Vec<Option<f64>> {
    let (mut count, mut sum, mut state) = (0, 0.0, None);
    let alpha = 2.0 / (window + 1) as f64;
    values
        .iter()
        .map(|value| {
            match value {
                None => {
                    count = 0;
                    sum = 0.0;
                    state = None;
                }
                Some(value) => {
                    if let Some(previous) = state {
                        state = Some(alpha * value + (1.0 - alpha) * previous);
                    } else {
                        count += 1;
                        sum += value;
                        if count == window {
                            state = Some(sum / window as f64);
                        }
                    }
                }
            }
            state
        })
        .collect()
}
/// SMA-seeded floating MACD, centered by exact integer subtraction for translation stability.
/// Existing integer-mean EMA conventions remain unchanged; this method is explicitly separate.
pub fn macd(values: &[i64], fast: usize, slow: usize, signal_window: usize) -> Result<Macd> {
    if fast < 2 || slow <= fast || slow > 100_000 || !(2..=100_000).contains(&signal_window) {
        return Err("invalid MACD windows".into());
    }
    let origin = values.first().copied().unwrap_or(0) as i128;
    let centered = values
        .iter()
        .map(|value| Some((*value as i128 - origin) as f64))
        .collect::<Vec<_>>();
    let fast = floating_ema(&centered, fast);
    let slow = floating_ema(&centered, slow);
    let line = fast
        .iter()
        .zip(&slow)
        .map(|(a, b)| match (a, b) {
            (Some(a), Some(b)) => Some(a - b),
            _ => None,
        })
        .collect::<Vec<_>>();
    let signal = floating_ema(&line, signal_window);
    let histogram = line
        .iter()
        .zip(&signal)
        .map(|(a, b)| match (a, b) {
            (Some(a), Some(b)) => Some(a - b),
            _ => None,
        })
        .collect();
    Ok(Macd {
        line,
        signal,
        histogram,
    })
}
#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bands {
    pub lower: i64,
    pub middle: i64,
    pub upper: i64,
}
/// Population variance uses checked exact centered integer sums. Final bands use
/// sqrt and round half-up to whole price units; arithmetic overflow fails closed.
pub fn bollinger(values: &[i64], window: usize, multiple_bps: u32) -> Result<Vec<Option<Bands>>> {
    if !(2..=100_000).contains(&window) || !(1..=100_000).contains(&multiple_bps) {
        return Err("invalid Bollinger parameters".into());
    }
    let origin = values.first().copied().unwrap_or(0) as i128;
    let (mut sum, mut squares) = (0_i128, 0_i128);
    let mut out = Vec::with_capacity(values.len());
    let round = |delta: f64| -> Result<i64> {
        if !delta.is_finite() {
            return Err("nonfinite Bollinger band".into());
        }
        let level = origin
            .checked_add((delta + 0.5).floor() as i128)
            .ok_or("Bollinger band overflow")?;
        i64::try_from(level).map_err(|_| "Bollinger band exceeds price representation".into())
    };
    for (i, value) in values.iter().enumerate() {
        if i >= window {
            let old = values[i - window] as i128 - origin;
            sum = sum.checked_sub(old).ok_or("Bollinger sum overflow")?;
            squares = squares
                .checked_sub(old.checked_mul(old).ok_or("Bollinger square overflow")?)
                .ok_or("Bollinger square sum overflow")?;
        }
        let delta = *value as i128 - origin;
        sum = sum.checked_add(delta).ok_or("Bollinger sum overflow")?;
        squares = squares
            .checked_add(
                delta
                    .checked_mul(delta)
                    .ok_or("Bollinger square overflow")?,
            )
            .ok_or("Bollinger square sum overflow")?;
        if i + 1 < window {
            out.push(None);
            continue;
        }
        let numerator = (window as i128)
            .checked_mul(squares)
            .and_then(|n| sum.checked_mul(sum).and_then(|s| n.checked_sub(s)))
            .ok_or("Bollinger variance overflow")?;
        if numerator < 0 {
            return Err("negative exact Bollinger variance".into());
        }
        let mean = sum as f64 / window as f64;
        let deviation = (numerator as f64).sqrt() / window as f64;
        let width = deviation * multiple_bps as f64 / 10000.0;
        out.push(Some(Bands {
            lower: round(mean - width)?,
            middle: round(mean)?,
            upper: round(mean + width)?,
        }));
    }
    Ok(out)
}

/// Explicit outward-quantized Wilder ATR, including the current closed candle.
/// Seed and every recurrence round upward to price units; no floating monetary distance.
pub fn atr_outward(candles: &[crate::candles::Candle], window: usize) -> Result<Vec<Option<i64>>> {
    if !(2..=100_000).contains(&window) {
        return Err("invalid ATR lookback".into());
    }
    let mut out = Vec::with_capacity(candles.len());
    let mut sum = 0_i128;
    let mut state: Option<i128> = None;
    for (i, candle) in candles.iter().enumerate() {
        let c = &candle.bid;
        if c.low <= 0
            || c.high < c.low
            || c.open < c.low
            || c.open > c.high
            || c.close < c.low
            || c.close > c.high
        {
            return Err("invalid ATR candle".into());
        }
        let mut tr = c.high as i128 - c.low as i128;
        if i > 0 {
            let previous = candles[i - 1].bid.close as i128;
            tr = tr
                .max((c.high as i128 - previous).abs())
                .max((c.low as i128 - previous).abs());
        }
        let numerator = if let Some(previous) = state {
            Some(
                previous
                    .checked_mul((window - 1) as i128)
                    .and_then(|n| n.checked_add(tr))
                    .ok_or("ATR recurrence overflow")?,
            )
        } else {
            sum = sum.checked_add(tr).ok_or("ATR seed overflow")?;
            (i + 1 >= window).then_some(sum)
        };
        state = numerator.map(|n| n / window as i128 + i128::from(n % window as i128 != 0));
        out.push(
            state
                .map(i64::try_from)
                .transpose()
                .map_err(|_| "ATR exceeds price representation".to_string())?,
        );
    }
    Ok(out)
}

/// Per-bar direction decision for a single strategy identity.
///
/// Unlike [`Mask`] (one boolean meaning "entry active"), a direction mask
/// answers: on this candle, does the strategy want LONG, SHORT, or SKIP?
///
/// This is the core of the bidirectional strategy contract: one strategy
/// identity carries two rule sets (long_rule, short_rule) and selects a
/// direction per completed candle. The same identity can trade LONG on
/// session A, SHORT on session B, and SKIP on session C — all within one
/// continuous backtest, never two separate strategies combined.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Direction {
    /// Long entry: signal active on a bullish condition.
    Long,
    /// Short entry: signal active on a bearish condition.
    Short,
    /// Skip: neither direction has a valid signal, or signals conflict
    /// (both rules fire on the same candle). No trade, no entry.
    Skip,
}

impl Direction {
    /// Direction sign for pricing / sizing arithmetic: Long = +1, Short = -1,
    /// Skip = 0. Returns 0 for Skip so direction-sensitive arithmetic is safe.
    pub fn sign(self) -> i8 {
        match self {
            Direction::Long => 1,
            Direction::Short => -1,
            Direction::Skip => 0,
        }
    }
}

/// A per-candle direction decision.
///
/// Backed by two dense masks (long, short) so both directions are inspectable
/// per candle without expanding to a full Boolean vector. Validation ensures
/// lengths match and no per-candle both-active edge is silently dropped: a
/// candle where both rules fire is reported as Skip (conflict), not silently
/// resolved to one side.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DirectionMask {
    pub long: Mask,
    pub short: Mask,
    pub len: usize,
}

impl DirectionMask {
    /// Build from long and short boolean vectors. Panics on length mismatch.
    pub fn from_bools(
        long_values: impl IntoIterator<Item = bool>,
        short_values: impl IntoIterator<Item = bool>,
    ) -> Result<Self> {
        let mut long_words = Vec::new();
        let mut short_words = Vec::new();
        let mut len = 0usize;
        let mut long_it = long_values.into_iter();
        let mut short_it = short_values.into_iter();
        let mut l = long_it.next();
        let mut s = short_it.next();
        while l.is_some() || s.is_some() {
            let ll = l.take();
            let ss = s.take();
            l = long_it.next();
            s = short_it.next();
            match (ll, ss) {
                (Some(l), Some(s)) => {
                    if len.is_multiple_of(64) {
                        long_words.push(0);
                        short_words.push(0);
                    }
                    if l {
                        long_words[len / 64] |= 1 << (len % 64);
                    }
                    if s {
                        short_words[len / 64] |= 1 << (len % 64);
                    }
                    len += 1;
                }
                (Some(_), None) => return Err("short mask shorter than long".into()),
                (None, Some(_s)) => return Err("long mask shorter than short".into()),
                (None, None) => {}
            }
        }
        Ok(Self {
            long: Mask::from_words(len, long_words)?,
            short: Mask::from_words(len, short_words)?,
            len,
        })
    }

    /// Per-candle direction decision: Long if long-only, Short if short-only,
    /// Skip if both or neither active on this candle.
    pub fn decision(&self, i: usize) -> Direction {
        if i >= self.len {
            return Direction::Skip;
        }
        let long = self.long.get(i);
        let short = self.short.get(i);
        match (long, short) {
            (true, false) => Direction::Long,
            (false, true) => Direction::Short,
            _ => Direction::Skip,
        }
    }

    /// True on candles where the long rule fires alone.
    pub fn has_long(&self, i: usize) -> bool {
        i < self.len && self.long.get(i)
    }

    /// True on candles where the short rule fires alone.
    pub fn has_short(&self, i: usize) -> bool {
        i < self.len && self.short.get(i)
    }

    /// Long rule fires (may coincide with short — caller resolves conflict).
    pub fn long_fires(&self, i: usize) -> bool {
        i < self.len && self.long.get(i)
    }

    /// Short rule fires (may coincide with short — caller resolves conflict).
    pub fn short_fires(&self, i: usize) -> bool {
        i < self.len && self.short.get(i)
    }

    /// Number of completed candles.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Number of candles where long fires.
    pub fn count_long(&self) -> usize {
        self.long.count()
    }

    /// Number of candles where short fires.
    pub fn count_short(&self) -> usize {
        self.short.count()
    }

    /// True when no candle fires either direction.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Validate long signal prefix against expected long signals.
    pub fn matches_long_prefix(&self, expected: &Mask, count: usize) -> Result<bool> {
        self.long.matches_prefix(expected, count)
    }

    /// Validate short signal prefix against expected short signals.
    pub fn matches_short_prefix(&self, expected: &Mask, count: usize) -> Result<bool> {
        self.short.matches_prefix(expected, count)
    }

    /// Directional trade count: candles where exactly one side fires.
    pub fn count_actions(&self) -> usize {
        self.long
            .words
            .iter()
            .zip(self.short.words.iter())
            .map(|(&l, &s)| (l ^ s).count_ones() as usize)
            .sum()
    }

    /// Validation: lengths match, no overflow.
    pub fn validate(&self) -> Result<()> {
        if self.long.len() != self.len || self.short.len() != self.len {
            return Err("direction mask length mismatch".into());
        }
        Ok(())
    }

    /// Iterate over long signal indices within prefix.
    pub fn set_indices_long_prefix(
        &self,
        count: usize,
    ) -> Result<impl Iterator<Item = usize> + '_> {
        self.long.set_indices_prefix(count)
    }

    /// Iterate over short signal indices within prefix.
    pub fn set_indices_short_prefix(
        &self,
        count: usize,
    ) -> Result<impl Iterator<Item = usize> + '_> {
        self.short.set_indices_prefix(count)
    }
}

impl From<DirectionMask> for Mask {
    fn from(dm: DirectionMask) -> Mask {
        // Long-only intent: an entry mask where a candle is active only if
        // it fires LONG. This is a lossy conversion (drops Short) used only
        // for callers that still need a boolean entry mask; new code should
        // consume DirectionMask directly.
        let mut words = vec![0u64; dm.len.div_ceil(64)];
        for i in 0..dm.len {
            if dm.long.get(i) && !dm.short.get(i) {
                let word = i / 64;
                let bit = i % 64;
                words[word] |= 1 << bit;
            }
        }
        Mask { words, len: dm.len }
    }
}
