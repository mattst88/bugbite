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
use crate::traits::{Api, Parse};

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

impl Parse for TimeUnit {
    fn parse(input: &mut &str) -> ModalResult<Self> {
        let checkpoint = input.checkpoint();
        alpha1
            .try_map(Self::from_str)
            .parse_next(input)
            .map_err(|err: ErrMode<ContextError>| {
                Self::VARIANTS.iter().fold(err, |acc, &suffix| {
                    acc.add_context(
                        input,
                        &checkpoint,
                        StrContext::Expected(StrContextValue::StringLiteral(suffix)),
                    )
                })
            })
    }
}

/// A non-zero relative time interval parsed from shorthand notation (e.g., `"1y"`, `"2m3d"`).
#[derive(DeserializeFromStr, SerializeDisplay, Debug, Clone)]
pub struct TimeSpan {
    /// Original unparsed string representation.
    raw: String,
    /// Parsed time span.
    span: Span,
}

impl PartialEq for TimeSpan {
    fn eq(&self, other: &Self) -> bool {
        self.raw == other.raw && self.span.fieldwise() == other.span.fieldwise()
    }
}

impl Eq for TimeSpan {}

impl PartialOrd<Timestamp> for TimeSpan {
    fn partial_cmp(&self, other: &Timestamp) -> Option<Ordering> {
        let ts = Timestamp::now()
            .to_zoned_datetime(TimeZone::UTC)
            .checked_sub(self.span())
            .ok()?
            .timestamp();

        ts.partial_cmp(other)
    }
}

impl PartialEq<Timestamp> for TimeSpan {
    fn eq(&self, _other: &Timestamp) -> bool {
        false
    }
}

impl TimeSpan {
    /// Returns the underlying time [`Span`].
    fn span(&self) -> Span {
        self.span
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
        let span: Span = repeat(1.., (Self::parse_value, TimeUnit::parse))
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
}

impl Parse for TimeSpan {
    fn parse(input: &mut &str) -> ModalResult<Self> {
        let (span, raw) = Self::parse_span.with_taken().parse_next(input)?;

        Ok(Self {
            raw: raw.to_string(),
            span,
        })
    }
}

impl FromStr for TimeSpan {
    type Err = Error;

    fn from_str(s: &str) -> crate::Result<Self> {
        Self::parse_str(s)
            .map_err(|e| Error::InvalidValue(format!("invalid time interval: {s}:\n{e}")))
    }
}

impl TryFrom<&str> for TimeSpan {
    type Error = Error;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl fmt::Display for TimeSpan {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.raw)
    }
}

impl AsRef<str> for TimeSpan {
    fn as_ref(&self) -> &str {
        &self.raw
    }
}

impl Api for TimeSpan {
    fn api(&self) -> String {
        let dt = Timestamp::now().to_zoned_datetime(TimeZone::UTC) - self.span();
        dt.strftime("%Y-%m-%dT%H:%M:%SZ").to_string()
    }
}

#[cfg(test)]
mod tests {
    use jiff::ToSpan;

    use crate::test::assert_err_re;

    use super::*;

    #[test]
    fn parse() {
        // invalid
        for s in ["", "1", "2h2"] {
            let err = TimeSpan::from_str(s).unwrap_err();
            assert_err_re!(err, format!("invalid time interval: {s}"));
        }

        // invalid unit
        for s in ["1z", "1seconds", "1ms"] {
            let err = TimeSpan::from_str(s).unwrap_err();
            assert_err_re!(err, format!("invalid time interval: {s}"));
        }

        // i32 overflow
        for unit in ["y", "m"] {
            let overflow = format!("{}{unit}", i32::MAX as i64 + 1);
            let err = TimeSpan::from_str(&overflow).unwrap_err();
            assert_err_re!(err, format!("invalid time interval: {overflow}"));
        }

        // i64 overflow
        for unit in ["w", "d", "h", "min", "s"] {
            let overflow = format!("{}{unit}", i64::MAX as i128 + 1);
            let err = TimeSpan::from_str(&overflow).unwrap_err();
            assert_err_re!(err, format!("invalid time interval: {overflow}"));
        }

        // valid
        for s in ["1y", "2m", "3w", "4d", "5h", "10min", "100s"] {
            let span: TimeSpan = s.try_into().unwrap();
            assert_eq!(span.to_string(), s);
            assert_eq!(span.as_ref(), s);

            // verify Api trait produces valid RFC3339 values
            let api = span.api();
            assert!(api.parse::<Timestamp>().is_ok());
        }
    }

    #[test]
    fn reject_zero_time_span() {
        for input in ["0y", "0m", "0w", "0d", "0h", "0min", "0s", "00d", "0y0m0d"] {
            let err = TimeSpan::from_str(input).unwrap_err();
            assert_err_re!(err, "non-zero time interval");
        }
    }

    #[test]
    fn partial_eq_time_span() {
        let a = TimeSpan::from_str("1y2m").unwrap();
        let b = TimeSpan::from_str("1y2m").unwrap();
        let diff_units = TimeSpan::from_str("14m").unwrap();
        let diff_raw = TimeSpan::from_str("01y2m").unwrap();

        assert_eq!(a, b);
        assert_ne!(a, diff_units);
        assert_ne!(a, diff_raw);
    }

    #[test]
    fn partial_eq_time_span_with_timestamp() {
        let span = TimeSpan::from_str("1d").unwrap();
        let now = Timestamp::now();

        assert_ne!(span, now);
        assert!(!span.eq(&now));
    }

    #[test]
    fn partial_ord_time_span_with_timestamp() {
        let span = TimeSpan::from_str("1d").unwrap();
        let now_utc = Timestamp::now().to_zoned_datetime(TimeZone::UTC);
        let older = now_utc.checked_sub(2.days()).unwrap().timestamp();
        let newer = now_utc.checked_sub(1.hour()).unwrap().timestamp();

        assert_eq!(span.partial_cmp(&older), Some(Ordering::Greater));
        assert!(span > older);

        assert_eq!(span.partial_cmp(&newer), Some(Ordering::Less));
        assert!(span < newer);

        // overflow returns None
        let huge = TimeSpan::from_str("19998y").unwrap();
        assert_eq!(huge.partial_cmp(&Timestamp::now()), None);
    }
}
