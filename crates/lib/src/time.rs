use std::cmp::Ordering;
use std::fmt;
use std::str::FromStr;

use jiff::Timestamp;
use serde_with::{DeserializeFromStr, SerializeDisplay};
use winnow::combinator::alt;
use winnow::error::{StrContext, StrContextValue};
use winnow::prelude::*;

use crate::Error;
use crate::traits::{Api, Parse};

mod span;
pub use span::TimeSpan;
mod point;
pub use point::TimePoint;

/// Either a time span [`TimeSpan`] (e.g., `"1y"`, `"2m"`) or a point [`TimePoint`] (e.g. `"2020-08-09"`).
#[derive(DeserializeFromStr, SerializeDisplay, Debug, Clone, PartialEq, Eq)]
pub enum TimeSpanOrPoint {
    /// A relative time offset from now.
    Span(TimeSpan),
    /// A fixed point in time.
    Point(TimePoint),
}

impl TimeSpanOrPoint {
    /// Returns a [`TimeSpanOrPoint::Point`] representing the current timestamp in UTC.
    pub fn now() -> Self {
        Self::Point(TimePoint::now())
    }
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

impl Parse for TimeSpanOrPoint {
    fn parse(input: &mut &str) -> ModalResult<Self> {
        alt((
            TimeSpan::parse.map(TimeSpanOrPoint::Span),
            TimePoint::parse.map(TimeSpanOrPoint::Point),
        ))
        .context(StrContext::Expected(StrContextValue::Description(
            "relative time span (e.g. 1y or 2m) or point (e.g. 2024-01-01)",
        )))
        .parse_next(input)
    }
}

impl FromStr for TimeSpanOrPoint {
    type Err = Error;

    fn from_str(s: &str) -> crate::Result<Self> {
        Self::parse_str(s)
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
    use jiff::{ToSpan, tz::TimeZone};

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

    #[test]
    fn compare_point_with_timestamp() {
        let point = TimeSpanOrPoint::from_str("2024-06-15T12:00:00Z").unwrap();
        let target: Timestamp = "2024-06-15T12:00:00Z".parse().unwrap();
        let before: Timestamp = "2024-06-15T11:59:59Z".parse().unwrap();
        let after: Timestamp = "2024-06-15T12:00:01Z".parse().unwrap();

        // Equality (both directions)
        assert_eq!(point, target);
        assert_eq!(target, point);
        assert_ne!(point, before);
        assert_ne!(before, point);

        // Ordering: point == target
        assert_eq!(point.partial_cmp(&target), Some(Ordering::Equal));
        assert_eq!(target.partial_cmp(&point), Some(Ordering::Equal));
        assert!(point <= target);
        assert!(point >= target);
        assert!(target <= point);
        assert!(target >= point);

        // Ordering: point > before (before < point)
        assert_eq!(point.partial_cmp(&before), Some(Ordering::Greater));
        assert_eq!(before.partial_cmp(&point), Some(Ordering::Less));
        assert!(point > before);
        assert!(before < point);

        // Ordering: point < after (after > point)
        assert_eq!(point.partial_cmp(&after), Some(Ordering::Less));
        assert_eq!(after.partial_cmp(&point), Some(Ordering::Greater));
        assert!(point < after);
        assert!(after > point);
    }

    #[test]
    fn compare_span_with_timestamp() {
        let span = TimeSpanOrPoint::from_str("1d").unwrap();
        let now_utc = Timestamp::now().to_zoned_datetime(TimeZone::UTC);
        let older_than_span = now_utc.checked_sub(2.days()).unwrap().timestamp();
        let newer_than_span = now_utc.checked_sub(1.hour()).unwrap().timestamp();

        // Span cutoff (~1d ago) > older_than_span (2d ago)
        assert_eq!(span.partial_cmp(&older_than_span), Some(Ordering::Greater));
        assert_eq!(older_than_span.partial_cmp(&span), Some(Ordering::Less));
        assert!(span > older_than_span);
        assert!(older_than_span < span);

        // Span cutoff (~1d ago) < newer_than_span (1h ago)
        assert_eq!(span.partial_cmp(&newer_than_span), Some(Ordering::Less));
        assert_eq!(newer_than_span.partial_cmp(&span), Some(Ordering::Greater));
        assert!(span < newer_than_span);
        assert!(newer_than_span > span);

        // PartialEq for Span: `value < other` (true when cutoff is before `other`, i.e., `other` is within the span)
        assert_eq!(span, newer_than_span);
        assert_eq!(newer_than_span, span);
        assert_ne!(span, older_than_span);
        assert_ne!(older_than_span, span);
    }
}
