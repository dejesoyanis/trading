//! Deterministic synthetic candles.
//!
//! The anchor `2026-01-01T00:00:00Z` is exclusive: no candle is timestamped on
//! that instant, and the clock is not consulted. Daily ranges are trailing
//! windows of one 365-day series, so overlapping timestamps are identical.
//! The hourly series is a separate resolution and is not an aggregation of
//! the daily bars. The calendar includes weekends.
//!
//! Prices are integer cents. The bucket mixer is not a price; cents are
//! combined with checked arithmetic.

use super::catalog::FixtureInstrument;

/// `2026-01-01T00:00:00Z` as UTC Unix seconds.
pub(crate) const ANCHOR_UNIX_SECONDS: i64 = 1_767_225_600;

const DAY_SECONDS: i64 = 86_400;
const HOUR_SECONDS: i64 = 3_600;
const DAILY_COUNT: i64 = 365;

/// Inclusive volume cap. Zero is allowed.
pub(crate) const MAX_VOLUME: u64 = 5_000_000;

/// Maximum bars returned by any range.
pub(crate) const MAX_BARS: usize = 365;

/// Requested fixture window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CandleRange {
    /// 24 hourly bars. Not an aggregation of the daily series.
    OneDay,
    /// 7 daily bars.
    OneWeek,
    /// 30 daily bars.
    OneMonth,
    /// 90 daily bars.
    ThreeMonths,
    /// 365 daily bars.
    OneYear,
}

impl CandleRange {
    /// Parses the wire token. The match is case-sensitive.
    pub(crate) fn parse(value: &str) -> Option<Self> {
        match value {
            "1D" => Some(Self::OneDay),
            "1W" => Some(Self::OneWeek),
            "1M" => Some(Self::OneMonth),
            "3M" => Some(Self::ThreeMonths),
            "1Y" => Some(Self::OneYear),
            _ => None,
        }
    }

    /// Wire token.
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::OneDay => "1D",
            Self::OneWeek => "1W",
            Self::OneMonth => "1M",
            Self::ThreeMonths => "3M",
            Self::OneYear => "1Y",
        }
    }

    /// `1h` for the hourly window and `1d` for daily windows.
    pub(crate) const fn interval(self) -> &'static str {
        match self {
            Self::OneDay => "1h",
            _ => "1d",
        }
    }

    const fn bar_count(self) -> usize {
        match self {
            Self::OneDay => 24,
            Self::OneWeek => 7,
            Self::OneMonth => 30,
            Self::ThreeMonths => 90,
            Self::OneYear => 365,
        }
    }

    const fn hourly(self) -> bool {
        matches!(self, Self::OneDay)
    }
}

/// One synthetic bar. Prices are cents so tests can check bounds without floats.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SyntheticCandle {
    /// UTC Unix seconds. Strictly after [`ANCHOR_UNIX_SECONDS`].
    pub time: i64,
    /// Open, in cents.
    pub open_cents: u32,
    /// High, in cents.
    pub high_cents: u32,
    /// Low, in cents.
    pub low_cents: u32,
    /// Close, in cents.
    pub close_cents: u32,
    /// Nonnegative volume, at most [`MAX_VOLUME`].
    pub volume: u64,
}

/// Generator failure. A correct catalog and range do not produce this.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SeriesBuildError;

/// Builds the window for `instrument` and `range`.
///
/// # Errors
///
/// Returns [`SeriesBuildError`] if checked arithmetic fails or a bar violates
/// its bounds. Those branches are defensive; the unit tests cover every
/// catalog id and range.
pub(crate) fn synthetic_candles(
    instrument: &FixtureInstrument,
    range: CandleRange,
) -> Result<Vec<SyntheticCandle>, SeriesBuildError> {
    let times = timestamps(range)?;
    if times.len() != range.bar_count() || times.len() > MAX_BARS {
        return Err(SeriesBuildError);
    }
    let mut candles = Vec::with_capacity(times.len());
    for time in times {
        if time <= ANCHOR_UNIX_SECONDS {
            return Err(SeriesBuildError);
        }
        let (open, high, low, close, volume) = price_cents(instrument.seed, time, range.hourly())?;
        candles.push(SyntheticCandle {
            time,
            open_cents: open,
            high_cents: high,
            low_cents: low,
            close_cents: close,
            volume,
        });
    }
    Ok(candles)
}

/// Formats cents as a decimal string with two places. This does not use floating point.
pub(crate) fn format_cents(cents: u32) -> String {
    format!("{}.{:02}", cents / 100, cents % 100)
}

fn timestamps(range: CandleRange) -> Result<Vec<i64>, SeriesBuildError> {
    if range.hourly() {
        let mut times = Vec::with_capacity(24);
        for hour in 1..=24 {
            times.push(hourly_timestamp(hour)?);
        }
        return Ok(times);
    }
    let count = i64::try_from(range.bar_count()).map_err(|_| SeriesBuildError)?;
    let start = DAILY_COUNT.checked_sub(count).ok_or(SeriesBuildError)?;
    let start = start.checked_add(1).ok_or(SeriesBuildError)?;
    let mut times = Vec::with_capacity(range.bar_count());
    for day in start..=DAILY_COUNT {
        times.push(daily_timestamp(day)?);
    }
    Ok(times)
}

fn daily_timestamp(day_index: i64) -> Result<i64, SeriesBuildError> {
    let offset = day_index.checked_mul(DAY_SECONDS).ok_or(SeriesBuildError)?;
    ANCHOR_UNIX_SECONDS
        .checked_add(offset)
        .ok_or(SeriesBuildError)
}

fn hourly_timestamp(hour_index: i64) -> Result<i64, SeriesBuildError> {
    let start = daily_timestamp(DAILY_COUNT)?;
    let offset = hour_index
        .checked_mul(HOUR_SECONDS)
        .ok_or(SeriesBuildError)?;
    start.checked_add(offset).ok_or(SeriesBuildError)
}

fn price_cents(
    seed: u32,
    time: i64,
    hourly: bool,
) -> Result<(u32, u32, u32, u32, u64), SeriesBuildError> {
    let bucket = u64::try_from(time).map_err(|_| SeriesBuildError)?;
    let kind = if hourly { 2 } else { 1 };
    let mixed = mix_bucket(u64::from(seed), bucket, kind);
    let base = 5_000_u32
        .checked_add(seed % 40_000)
        .ok_or(SeriesBuildError)?;
    let wobble = u32::try_from(mixed % 2_000).map_err(|_| SeriesBuildError)?;
    let open = base.checked_add(wobble).ok_or(SeriesBuildError)?;
    let delta = u32::try_from((mixed >> 11) % 401).map_err(|_| SeriesBuildError)?;
    let close = open
        .checked_add(delta)
        .ok_or(SeriesBuildError)?
        .checked_sub(200)
        .ok_or(SeriesBuildError)?;
    let high_extra = u32::try_from((mixed >> 21) % 300).map_err(|_| SeriesBuildError)?;
    let low_extra = u32::try_from((mixed >> 31) % 300).map_err(|_| SeriesBuildError)?;
    let high = open
        .max(close)
        .checked_add(high_extra)
        .ok_or(SeriesBuildError)?;
    let low = open
        .min(close)
        .checked_sub(low_extra)
        .ok_or(SeriesBuildError)?;
    if open == 0 || close == 0 || low == 0 || low > open.min(close) || high < open.max(close) {
        return Err(SeriesBuildError);
    }
    let volume = (mixed >> 40) % (MAX_VOLUME + 1);
    Ok((open, high, low, close, volume))
}

/// Non-cryptographic mixer. Wrapping here is the hash step, not a price.
fn mix_bucket(seed: u64, bucket: u64, kind: u64) -> u64 {
    let mut value = seed
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add(bucket)
        .wrapping_add(kind.wrapping_mul(0x6C62_272E_07BB_0142));
    value = (value ^ (value >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    value = (value ^ (value >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    value ^ (value >> 31)
}

#[cfg(test)]
mod tests {
    use super::{ANCHOR_UNIX_SECONDS, CandleRange, MAX_VOLUME, format_cents, synthetic_candles};
    use crate::fixtures::catalog::{CATALOG, find_instrument};

    fn weekday_sunday0(unix: i64) -> i64 {
        (unix.div_euclid(86_400) + 4).rem_euclid(7)
    }

    #[test]
    fn anchor_is_the_expected_utc_instant() {
        assert_eq!(ANCHOR_UNIX_SECONDS, 20_454 * 86_400);
        assert_eq!(weekday_sunday0(ANCHOR_UNIX_SECONDS), 4);
    }

    #[test]
    fn cents_format_has_two_decimal_places() {
        assert_eq!(format_cents(1_234), "12.34");
        assert_eq!(format_cents(5), "0.05");
        assert_eq!(format_cents(100), "1.00");
    }

    #[test]
    fn invalid_ranges_are_rejected() {
        assert!(CandleRange::parse("1M").is_some());
        assert!(CandleRange::parse("1d").is_none());
        assert!(CandleRange::parse("2Y").is_none());
        assert!(CandleRange::parse("").is_none());
    }

    #[test]
    fn every_instrument_and_range_meets_the_bar_invariants() {
        for instrument in CATALOG {
            for range in [
                CandleRange::OneDay,
                CandleRange::OneWeek,
                CandleRange::OneMonth,
                CandleRange::ThreeMonths,
                CandleRange::OneYear,
            ] {
                let first = synthetic_candles(instrument, range).expect("series");
                let second = synthetic_candles(instrument, range).expect("repeat");
                assert_eq!(first, second);
                assert_eq!(first.len(), range.bar_count());
                assert!(first.len() <= 365);
                for window in first.windows(2) {
                    assert!(window[0].time < window[1].time);
                }
                for candle in &first {
                    assert!(candle.time > ANCHOR_UNIX_SECONDS);
                    assert!(candle.open_cents > 0);
                    assert!(candle.close_cents > 0);
                    assert!(candle.low_cents > 0);
                    assert!(candle.low_cents <= candle.open_cents.min(candle.close_cents));
                    assert!(candle.high_cents >= candle.open_cents.max(candle.close_cents));
                    assert!(candle.volume <= MAX_VOLUME);
                    for cents in [
                        candle.open_cents,
                        candle.high_cents,
                        candle.low_cents,
                        candle.close_cents,
                    ] {
                        let text = format_cents(cents);
                        assert!(text.contains('.'));
                        let (whole, frac) = text.split_once('.').expect("decimal");
                        assert_eq!(frac.len(), 2);
                        assert_eq!(
                            whole.parse::<u32>().expect("whole") * 100
                                + frac.parse::<u32>().expect("frac"),
                            cents
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn daily_windows_share_identical_bars_and_include_weekends() {
        let instrument = find_instrument("fixture-aapl").expect("aapl");
        let year = synthetic_candles(instrument, CandleRange::OneYear).expect("year");
        assert_eq!(
            year.first().expect("first").time,
            ANCHOR_UNIX_SECONDS + 86_400
        );
        assert_eq!(
            year.last().expect("last").time,
            ANCHOR_UNIX_SECONDS + 365 * 86_400
        );
        for range in [
            CandleRange::OneWeek,
            CandleRange::OneMonth,
            CandleRange::ThreeMonths,
        ] {
            let window = synthetic_candles(instrument, range).expect("window");
            let start = year.len() - window.len();
            assert_eq!(window.as_slice(), &year[start..]);
        }
        let week = synthetic_candles(instrument, CandleRange::OneWeek).expect("week");
        let weekdays: Vec<i64> = week
            .iter()
            .map(|candle| weekday_sunday0(candle.time))
            .collect();
        assert!(weekdays.contains(&6), "saturday in {weekdays:?}");
        assert!(weekdays.contains(&0), "sunday in {weekdays:?}");
    }

    #[test]
    fn hourly_series_is_separate_from_the_daily_series() {
        let instrument = find_instrument("fixture-msft").expect("msft");
        let hourly = synthetic_candles(instrument, CandleRange::OneDay).expect("hourly");
        let daily = synthetic_candles(instrument, CandleRange::OneYear).expect("daily");
        assert_eq!(hourly.len(), 24);
        assert_eq!(CandleRange::OneDay.interval(), "1h");
        assert_eq!(CandleRange::OneMonth.interval(), "1d");
        for candle in &hourly {
            assert!(daily.iter().all(|bar| bar.time != candle.time));
        }
        let other = find_instrument("fixture-spy").expect("spy");
        assert_ne!(
            synthetic_candles(instrument, CandleRange::OneMonth).expect("msft"),
            synthetic_candles(other, CandleRange::OneMonth).expect("spy")
        );
    }
}
