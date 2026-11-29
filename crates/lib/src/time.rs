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

mod delta;
pub use delta::TimeDelta;
use delta::parse_time_delta;
mod r#static;
pub use r#static::TimeStatic;
use r#static::parse_time_static;

/// Either a relative [`TimeDelta`] (e.g., `"1y"`, `"2m"`) or a static [`TimeStatic`] (e.g. `"2020-08-09"`).
#[derive(DeserializeFromStr, SerializeDisplay, Debug, Clone, PartialEq, Eq)]
pub enum TimeDeltaOrStatic {
    /// A relative time offset from now.
    Delta(TimeDelta),
    /// A fixed point in time.
    Static(TimeStatic),
}

impl PartialOrd<Timestamp> for TimeDeltaOrStatic {
    fn partial_cmp(&self, other: &Timestamp) -> Option<Ordering> {
        match self {
            Self::Delta(value) => value.partial_cmp(other),
            Self::Static(value) => value.partial_cmp(other),
        }
    }
}

impl PartialOrd<TimeDeltaOrStatic> for Timestamp {
    fn partial_cmp(&self, other: &TimeDeltaOrStatic) -> Option<Ordering> {
        other.partial_cmp(self)
    }
}

impl PartialEq<Timestamp> for TimeDeltaOrStatic {
    fn eq(&self, other: &Timestamp) -> bool {
        match self {
            Self::Delta(value) => value < other,
            Self::Static(value) => value.eq(other),
        }
    }
}

impl PartialEq<TimeDeltaOrStatic> for Timestamp {
    fn eq(&self, other: &TimeDeltaOrStatic) -> bool {
        other.eq(self)
    }
}

/// Parses a [`TimeDeltaOrStatic`] from a stream, trying relative deltas before static dates.
pub(crate) fn parse_time_delta_or_static(input: &mut &str) -> ModalResult<TimeDeltaOrStatic> {
    alt((
        parse_time_delta.map(TimeDeltaOrStatic::Delta),
        parse_time_static.map(TimeDeltaOrStatic::Static),
    ))
    .context(StrContext::Expected(StrContextValue::Description(
        "relative time delta (e.g. 1y or 2m) or static timestamp/date (e.g. 2024-01-01)",
    )))
    .parse_next(input)
}

impl FromStr for TimeDeltaOrStatic {
    type Err = Error;

    fn from_str(s: &str) -> crate::Result<Self> {
        parse_time_delta_or_static
            .parse(s)
            .map_err(|e| Error::InvalidValue(format!("invalid time value: {s}:\n{e}")))
    }
}

impl fmt::Display for TimeDeltaOrStatic {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Delta(value) => value.fmt(f),
            Self::Static(value) => value.fmt(f),
        }
    }
}

impl AsRef<str> for TimeDeltaOrStatic {
    fn as_ref(&self) -> &str {
        match self {
            Self::Delta(value) => value.as_ref(),
            Self::Static(value) => value.as_ref(),
        }
    }
}

impl Api for TimeDeltaOrStatic {
    fn api(&self) -> String {
        match self {
            Self::Delta(value) => value.api(),
            Self::Static(value) => value.api(),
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
            let err = TimeDeltaOrStatic::from_str(s).unwrap_err();
            assert_err_re!(err, format!("invalid time value: {s}"));
        }

        // valid
        for s in ["0000", "0001", "2020", "2020-08-09", "1y", "2m", "3d"] {
            let time = TimeDeltaOrStatic::from_str(s).unwrap();
            assert_eq!(time.to_string(), s);
            assert_eq!(time.as_ref(), s);
            let api = time.api();
            assert!(api.parse::<Timestamp>().is_ok());
        }
    }
}
