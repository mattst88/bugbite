use std::fmt;
use std::str::FromStr;

use itertools::Itertools;
use serde_with::{DeserializeFromStr, SerializeDisplay};
use winnow::combinator::{alt, eof, separated};
use winnow::error::{ContextError, ErrMode, StrContext, StrContextValue};
use winnow::prelude::*;
use winnow::token::take_while;

use crate::Error;
use crate::traits::Parse;

use super::MaybeStdinVec;

/// Either a boolean existence check (`true`/`false`) or a comma-separated list of values.
#[derive(DeserializeFromStr, SerializeDisplay, Debug, PartialEq, Eq, Clone)]
pub enum ExistsOrValues<T> {
    /// Whether the field exists (`true` or `false`).
    Exists(bool),
    /// One or more comma-separated field values.
    Values(Vec<T>),
}

impl<T> ExistsOrValues<MaybeStdinVec<T>> {
    /// Flattens nested [`MaybeStdinVec`] items into a single [`Vec<T>`].
    pub fn flatten(self) -> ExistsOrValues<T> {
        match self {
            Self::Exists(value) => ExistsOrValues::Exists(value),
            Self::Values(values) => ExistsOrValues::Values(values.into_iter().flatten().collect()),
        }
    }
}

impl<T: FromStr + Clone> ExistsOrValues<T> {
    /// Parses a single comma-delimited item using [`FromStr`].
    fn parse_item(input: &mut &str) -> ModalResult<T> {
        let item = take_while(0.., |c| c != ',').parse_next(input)?;
        item.parse::<T>()
            .map_err(|_| ErrMode::Backtrack(ContextError::new()))
    }
}

impl<T: FromStr + Clone> Parse for ExistsOrValues<T> {
    fn parse(input: &mut &str) -> ModalResult<Self> {
        alt((
            ("true", eof).value(Self::Exists(true)),
            ("false", eof).value(Self::Exists(false)),
            separated(1.., Self::parse_item, ',').map(Self::Values),
        ))
        .context(StrContext::Expected(StrContextValue::Description(
            "boolean ('true' or 'false') or comma-separated values",
        )))
        .parse_next(input)
    }
}

impl<T: FromStr + Clone> FromStr for ExistsOrValues<T> {
    type Err = Error;

    fn from_str(s: &str) -> crate::Result<Self> {
        Self::parse_str(s)
            .map_err(|e| Error::InvalidValue(format!("invalid exists or values: {s}:\n{e}")))
    }
}

impl<T: fmt::Display> fmt::Display for ExistsOrValues<T> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Exists(value) => value.fmt(f),
            Self::Values(values) => values.iter().join(",").fmt(f),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse() {
        // invalid
        for s in ["1,abc,3", "", ","] {
            assert!(ExistsOrValues::<u32>::from_str(s).is_err());
        }

        // Boolean existence variants
        assert_eq!(
            ExistsOrValues::<u32>::from_str("true").unwrap(),
            ExistsOrValues::Exists(true)
        );
        assert_eq!(
            ExistsOrValues::<u32>::from_str("false").unwrap(),
            ExistsOrValues::Exists(false)
        );

        // Single and comma-separated values
        assert_eq!(
            ExistsOrValues::<u32>::from_str("42").unwrap(),
            ExistsOrValues::Values(vec![42])
        );
        assert_eq!(
            ExistsOrValues::<u32>::from_str("1,2,3").unwrap(),
            ExistsOrValues::Values(vec![1, 2, 3])
        );

        // Comma-separated "true,false" falls back to Values instead of partial Exists match
        assert_eq!(
            ExistsOrValues::<String>::from_str("true,false").unwrap(),
            ExistsOrValues::Values(vec!["true".to_string(), "false".to_string()])
        );
    }
}
