use std::cmp::Ordering;
use std::fmt;
use std::str::FromStr;

use jiff::{Span, Timestamp, tz::TimeZone};
use serde_with::{DeserializeFromStr, SerializeDisplay};
use strum::{EnumString, VariantNames};
use winnow::ascii::{alpha1, digit1};
use winnow::combinator::{fail, repeat};
use winnow::error::{AddContext, ContextError, ErrMode, StrContext, StrContextValue};
use winnow::prelude::*;

use crate::Error;
use crate::traits::Api;

/// Supported calendar and clock units for relative time intervals.
#[derive(Debug, Clone, Copy, PartialEq, Eq, EnumString, VariantNames)]
enum TimeUnit {
    /// Calendar years (`y`).
    #[strum(serialize = "y")]
    Years,
    /// Calendar months (`m`).
    #[strum(serialize = "m")]
    Months,
    /// Calendar weeks (`w`).
    #[strum(serialize = "w")]
    Weeks,
    /// Calendar days (`d`).
    #[strum(serialize = "d")]
    Days,
    /// Clock hours (`h`).
    #[strum(serialize = "h")]
    Hours,
    /// Clock minutes (`min`).
    #[strum(serialize = "min")]
    Minutes,
    /// Clock seconds (`s`).
    #[strum(serialize = "s")]
    Seconds,
}

impl TimeUnit {
    /// Applies `value` of this unit to the given [`Span`], returning an updated [`Span`].
    fn apply(self, span: Span, value: i64) -> Result<Span, jiff::Error> {
        match self {
            Self::Years => span.try_years(value),
            Self::Months => span.try_months(value),
            Self::Weeks => span.try_weeks(value),
            Self::Days => span.try_days(value),
            Self::Hours => span.try_hours(value),
            Self::Minutes => span.try_minutes(value),
            Self::Seconds => span.try_seconds(value),
        }
    }
}

/// Parses a single [`TimeUnit`] suffix.
fn parse_unit(input: &mut &str) -> ModalResult<TimeUnit> {
    let checkpoint = input.checkpoint();
    alpha1
        .try_map(TimeUnit::from_str)
        .parse_next(input)
        .map_err(|err: ErrMode<ContextError>| {
            TimeUnit::VARIANTS.iter().fold(err, |acc, &suffix| {
                acc.add_context(
                    input,
                    &checkpoint,
                    StrContext::Expected(StrContextValue::StringLiteral(suffix)),
                )
            })
        })
}

/// Parses a non-negative integer magnitude for a time unit.
fn parse_value(input: &mut &str) -> ModalResult<i64> {
    digit1
        .try_map(str::parse::<i64>)
        .context(StrContext::Expected(StrContextValue::Description(
            "integer time value",
        )))
        .parse_next(input)
}

/// Parses one or more `<value><unit>` pairs into a non-zero [`Span`].
fn parse_span(input: &mut &str) -> ModalResult<Span> {
    let span: Span = repeat(1.., (parse_value, parse_unit))
        .try_fold(Span::new, |acc, (val, unit)| unit.apply(acc, val))
        .parse_next(input)?;

    if span.is_zero() {
        return fail
            .context(StrContext::Expected(StrContextValue::Description(
                "non-zero time interval",
            )))
            .parse_next(input);
    }

    Ok(span)
}

/// A non-zero relative time interval parsed from shorthand notation (e.g., `"1y"`, `"2m3d"`).
#[derive(DeserializeFromStr, SerializeDisplay, Debug, Clone)]
pub struct TimeDelta {
    /// Original unparsed string representation.
    raw: String,
    /// Parsed time span.
    delta: Span,
}

impl PartialEq for TimeDelta {
    fn eq(&self, other: &Self) -> bool {
        self.raw == other.raw && self.delta.fieldwise() == other.delta.fieldwise()
    }
}

impl Eq for TimeDelta {}

impl PartialOrd<Timestamp> for TimeDelta {
    fn partial_cmp(&self, other: &Timestamp) -> Option<Ordering> {
        let ts = Timestamp::now()
            .to_zoned_datetime(TimeZone::UTC)
            .checked_sub(self.delta())
            .ok()?
            .timestamp();

        ts.partial_cmp(other)
    }
}

impl PartialEq<Timestamp> for TimeDelta {
    fn eq(&self, _other: &Timestamp) -> bool {
        false
    }
}

impl TimeDelta {
    /// Returns the underlying [`Span`] represented by this delta.
    fn delta(&self) -> Span {
        self.delta
    }
}

/// Parses a [`TimeDelta`] from a stream, capturing the matched slice as its raw representation.
pub(crate) fn parse_time_delta(input: &mut &str) -> ModalResult<TimeDelta> {
    let (delta, raw) = parse_span.with_taken().parse_next(input)?;

    Ok(TimeDelta {
        raw: raw.to_string(),
        delta,
    })
}

impl FromStr for TimeDelta {
    type Err = Error;

    fn from_str(s: &str) -> crate::Result<Self> {
        parse_time_delta
            .parse(s)
            .map_err(|e| Error::InvalidValue(format!("invalid time interval: {s}:\n{e}")))
    }
}

impl TryFrom<&str> for TimeDelta {
    type Error = Error;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl fmt::Display for TimeDelta {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.raw)
    }
}

impl AsRef<str> for TimeDelta {
    fn as_ref(&self) -> &str {
        &self.raw
    }
}

impl Api for TimeDelta {
    fn api(&self) -> String {
        let dt = Timestamp::now().to_zoned_datetime(TimeZone::UTC) - self.delta();
        dt.strftime("%Y-%m-%dT%H:%M:%SZ").to_string()
    }
}

#[cfg(test)]
mod tests {
    use crate::test::assert_err_re;

    use super::*;

    #[test]
    fn parse() {
        // invalid
        for s in ["", "1", "2h2"] {
            let err = TimeDelta::from_str(s).unwrap_err();
            assert_err_re!(err, format!("invalid time interval: {s}"));
        }

        // invalid unit
        for s in ["1z", "1seconds", "1ms"] {
            let err = TimeDelta::from_str(s).unwrap_err();
            assert_err_re!(err, format!("invalid time interval: {s}"));
        }

        // i32 overflow
        for unit in ["y", "m"] {
            let value = "2147483648";
            let s = format!("{value}{unit}");
            let err = TimeDelta::from_str(&s).unwrap_err();
            assert_err_re!(err, format!("invalid time interval: {s}"));
        }

        // i64 overflow
        for unit in ["w", "d", "h", "min", "s"] {
            let value = "9223372036854775808";
            let s = format!("{value}{unit}");
            let err = TimeDelta::from_str(&s).unwrap_err();
            assert_err_re!(err, format!("invalid time interval: {s}"));
        }

        // valid
        for s in ["1y", "2m", "3w", "4d", "5h", "10min", "100s"] {
            let delta: TimeDelta = s.try_into().unwrap();
            assert_eq!(delta.to_string(), s);
            assert_eq!(delta.as_ref(), s);

            // verify Api trait produces valid RFC3339 values
            let api = delta.api();
            assert!(api.parse::<Timestamp>().is_ok());
        }
    }
}
