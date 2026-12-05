use byte_unit::Byte;
use serde::{Deserialize, Deserializer};
use strum::AsRefStr;

/// Deserialize number as a Byte object.
pub(crate) fn byte_object<'de, D: Deserializer<'de>>(d: D) -> Result<Byte, D::Error> {
    u64::deserialize(d).map(Byte::from_u64)
}

/// Deserialize an empty string as None.
pub fn non_empty_str<'de, D: Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    Option::deserialize(d).map(|o| o.filter(|s: &String| !s.is_empty()))
}

/// Delimiters used to split serialized string lists into vectors.
#[derive(Debug, Clone, Copy, AsRefStr)]
pub enum Separator {
    /// Single comma delimiter (`,`).
    #[strum(serialize = ",")]
    Comma,
    /// Comma followed by a single space (`, `).
    #[strum(serialize = ", ")]
    CommaSpace,
    /// Single ASCII space delimiter (` `).
    #[strum(serialize = " ")]
    Space,
}

/// Deserializes a delimited string into a `Vec<String>`, returning an empty vector for `""`.
pub(crate) fn deserialize_separated<'de, D>(
    deserializer: D,
    sep: Separator,
) -> Result<Vec<String>, D::Error>
where
    D: Deserializer<'de>,
{
    let s = String::deserialize(deserializer)?;
    if s.is_empty() {
        Ok(Vec::new())
    } else {
        Ok(s.split(sep.as_ref()).map(String::from).collect())
    }
}

/// Deserializes a `", "`-delimited string into a `Vec<String>`.
pub fn comma_space_separated<'de, D>(d: D) -> Result<Vec<String>, D::Error>
where
    D: Deserializer<'de>,
{
    deserialize_separated(d, Separator::CommaSpace)
}

/// Deserializes a `","`-delimited string into a `Vec<String>`.
pub fn comma_separated<'de, D>(d: D) -> Result<Vec<String>, D::Error>
where
    D: Deserializer<'de>,
{
    deserialize_separated(d, Separator::Comma)
}
