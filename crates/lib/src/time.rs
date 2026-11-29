use std::cmp::Ordering;
use std::fmt;
use std::str::FromStr;

use jiff::Timestamp;
use serde_with::{DeserializeFromStr, SerializeDisplay};
use winnow::combinator::alt;
use winnow::error::{StrContext, StrContextValue};
use winnow::prelude::*;

use crate::Error;
use crate::traits::Api;

mod span;
pub use span::TimeSpan;
use span::parse_time_span;
mod point;
pub use point::TimePoint;
use point::parse_time_point;

/// Either a time span [`TimeSpan`] (e.g., `"1y"`, `"2m"`) or a point [`TimePoint`] (e.g. `"2020-08-09"`).
#[derive(DeserializeFromStr, SerializeDisplay, Debug, Clone, PartialEq, Eq)]
pub enum TimeSpanOrPoint {
    /// A relative time offset from now.
    Span(TimeSpan),
    /// A fixed point in time.
    Point(TimePoint),
}

impl PartialOrd<Timestamp> for TimeSpanOrPoint {
    fn partial_cmp(&self, other: &Timestamp) -> Option<Ordering> {
        match self {
            Self::Span(value) => value.partial_cmp(other),
            Self::Point(value) => value.partial_cmp(other),
        }
    }
}

impl PartialOrd<TimeSpanOrPoint> for Timestamp {
    fn partial_cmp(&self, other: &TimeSpanOrPoint) -> Option<Ordering> {
        other.partial_cmp(self).map(Ordering::reverse)
    }
}

impl PartialEq<Timestamp> for TimeSpanOrPoint {
    fn eq(&self, other: &Timestamp) -> bool {
        match self {
            Self::Span(value) => value < other,
            Self::Point(value) => value.eq(other),
        }
    }
}

impl PartialEq<TimeSpanOrPoint> for Timestamp {
    fn eq(&self, other: &TimeSpanOrPoint) -> bool {
        other.eq(self)
    }
}

/// Parses a [`TimeSpanOrPoint`] from a stream, trying relative time spans before points.
pub(crate) fn parse_time_span_or_point(input: &mut &str) -> ModalResult<TimeSpanOrPoint> {
    alt((
        parse_time_span.map(TimeSpanOrPoint::Span),
        parse_time_point.map(TimeSpanOrPoint::Point),
    ))
    .context(StrContext::Expected(StrContextValue::Description(
        "relative time span (e.g. 1y or 2m) or point (e.g. 2024-01-01)",
    )))
    .parse_next(input)
}

impl FromStr for TimeSpanOrPoint {
    type Err = Error;

    fn from_str(s: &str) -> crate::Result<Self> {
        parse_time_span_or_point
            .parse(s)
            .map_err(|e| Error::InvalidValue(format!("invalid time value: {s}:\n{e}")))
    }
}

impl fmt::Display for TimeSpanOrPoint {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Span(value) => value.fmt(f),
            Self::Point(value) => value.fmt(f),
        }
    }
}

impl AsRef<str> for TimeSpanOrPoint {
    fn as_ref(&self) -> &str {
        match self {
            Self::Span(value) => value.as_ref(),
            Self::Point(value) => value.as_ref(),
        }
    }
}

impl Api for TimeSpanOrPoint {
    fn api(&self) -> String {
        match self {
            Self::Span(value) => value.api(),
            Self::Point(value) => value.api(),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::test::assert_err_re;

    use super::*;

    #[test]
    fn parse() {
        // invalid
        for s in ["", "0", "1", "-1", "01:02:03"] {
            let err = TimeSpanOrPoint::from_str(s).unwrap_err();
            assert_err_re!(err, format!("invalid time value: {s}"));
        }

        // valid
        for s in ["0000", "0001", "2020", "2020-08-09", "1y", "2m", "3d"] {
            let time = TimeSpanOrPoint::from_str(s).unwrap();
            assert_eq!(time.to_string(), s);
            assert_eq!(time.as_ref(), s);
            let api = time.api();
            assert!(api.parse::<Timestamp>().is_ok());
        }
    }
}
