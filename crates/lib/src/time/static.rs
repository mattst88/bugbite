use std::cmp::Ordering;
use std::fmt;
use std::str::FromStr;

use jiff::{Timestamp, civil::Date, tz::Offset};
use serde_with::{DeserializeFromStr, SerializeDisplay};
use winnow::combinator::{alt, opt, preceded};
use winnow::error::{StrContext, StrContextValue};
use winnow::prelude::*;
use winnow::token::take_while;

use crate::Error;
use crate::traits::Api;

#[derive(DeserializeFromStr, SerializeDisplay, Debug, Clone, PartialEq, Eq)]
pub struct TimeStatic {
    raw: String,
    value: Timestamp,
}

impl PartialOrd<Timestamp> for TimeStatic {
    fn partial_cmp(&self, other: &Timestamp) -> Option<Ordering> {
        self.value.partial_cmp(other)
    }
}

impl PartialEq<Timestamp> for TimeStatic {
    fn eq(&self, other: &Timestamp) -> bool {
        &self.value == other
    }
}

/// Parses a 4-digit calendar year (`YYYY`).
fn parse_year(input: &mut &str) -> ModalResult<i16> {
    take_while(4..=4, |c: char| c.is_ascii_digit())
        .try_map(str::parse::<i16>)
        .context(StrContext::Expected(StrContextValue::Description(
            "4-digit year (YYYY)",
        )))
        .parse_next(input)
}

/// Parses a 2-digit month (`MM`) or day (`DD`) component.
fn parse_two_digits(input: &mut &str) -> ModalResult<i8> {
    take_while(2..=2, |c: char| c.is_ascii_digit())
        .try_map(str::parse::<i8>)
        .parse_next(input)
}

/// Parses a shorthand date (`YYYY`, `YYYY-MM`, or `YYYY-MM-DD`) into a [`Timestamp`].
fn parse_partial_date(input: &mut &str) -> ModalResult<Timestamp> {
    let year = parse_year.parse_next(input)?;
    let (month, day) = opt(preceded(
        '-',
        (parse_two_digits, opt(preceded('-', parse_two_digits))),
    ))
    .parse_next(input)?
    .map_or((1, 1), |(m, d)| (m, d.unwrap_or(1)));

    let date = Date::new(year, month, day)
        .map_err(|_| winnow::error::ErrMode::Backtrack(winnow::error::ContextError::new()))?;

    Offset::UTC
        .to_timestamp(date.at(0, 0, 0, 0))
        .map_err(|_| winnow::error::ErrMode::Backtrack(winnow::error::ContextError::new()))
}

/// Parses a full RFC 3339 timestamp token (e.g., `"2024-03-13T14:02:53Z"`).
fn parse_rfc3339_timestamp(input: &mut &str) -> ModalResult<Timestamp> {
    // Consume up to whitespace or query delimiter so this works inside search grammars too.
    take_while(1.., |c: char| !c.is_whitespace())
        .try_map(Timestamp::from_str)
        .context(StrContext::Expected(StrContextValue::Description(
            "RFC 3339 timestamp",
        )))
        .parse_next(input)
}

/// Parses a [`TimeStatic`] value (`"now"`, RFC 3339 timestamp, or `YYYY[-MM[-DD]]`).
pub(crate) fn parse_time_static(input: &mut &str) -> ModalResult<TimeStatic> {
    let (value, raw) = alt((
        "now".map(|_| Timestamp::now()),
        parse_rfc3339_timestamp,
        parse_partial_date,
    ))
    .with_taken()
    .parse_next(input)?;

    Ok(TimeStatic {
        raw: raw.to_string(),
        value,
    })
}

impl FromStr for TimeStatic {
    type Err = Error;

    fn from_str(s: &str) -> crate::Result<Self> {
        parse_time_static
            .parse(s)
            .map_err(|e| Error::InvalidValue(format!("invalid static time: {s}:\n{e}")))
    }
}

impl fmt::Display for TimeStatic {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.raw)
    }
}

impl AsRef<str> for TimeStatic {
    fn as_ref(&self) -> &str {
        &self.raw
    }
}

impl Api for TimeStatic {
    fn api(&self) -> String {
        self.value.strftime("%Y-%m-%dT%H:%M:%SZ").to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse() {
        // invalid
        for s in ["", "0", "-1", "01:02:03"] {
            assert!(TimeStatic::from_str(s).is_err());
        }

        // valid
        for (s, api) in [
            ("0000", "0000-01-01T00:00:00Z"),
            ("0001", "0001-01-01T00:00:00Z"),
            ("2020", "2020-01-01T00:00:00Z"),
            ("2020-08", "2020-08-01T00:00:00Z"),
            ("2020-08-09", "2020-08-09T00:00:00Z"),
            ("1996-12-19T16:39:57-08:00", "1996-12-20T00:39:57Z"),
            ("2012-12-12T12:12:12Z", "2012-12-12T12:12:12Z"),
        ] {
            let time = TimeStatic::from_str(s).unwrap();
            assert_eq!(time.to_string(), s);
            assert_eq!(time.as_ref(), s);
            assert_eq!(time.api(), api);
        }
    }
}
