use pyo3::prelude::*;

/// A single item identifier or sequence of identifiers.
///
/// Supports numeric IDs (`123`), string IDs/aliases (`"123"` or `"tracker-alias"`),
/// or sequences of either (`[123, 456]` or `["123", "456"]`).
#[derive(FromPyObject)]
pub(crate) enum ItemId {
    /// A single numeric ID (e.g., `123`).
    Int(u64),
    /// A single string ID or alias (e.g., `"123"`).
    Str(String),
    /// A sequence of numeric IDs (e.g., `[123, 456]`).
    ManyInts(Vec<u64>),
    /// A sequence of string IDs or aliases (e.g., `["123", "456"]`).
    ManyStrs(Vec<String>),
}

impl IntoIterator for ItemId {
    type Item = String;
    type IntoIter = std::vec::IntoIter<String>;

    fn into_iter(self) -> Self::IntoIter {
        let vec = match self {
            Self::Int(id) => vec![id.to_string()],
            Self::Str(id) => vec![id],
            Self::ManyInts(ids) => ids.into_iter().map(|id| id.to_string()).collect(),
            Self::ManyStrs(ids) => ids,
        };
        vec.into_iter()
    }
}

/// Accepts either a single string or a sequence of strings from Python.
#[derive(FromPyObject)]
pub(crate) enum StrOrList {
    Single(String),
    Many(Vec<String>),
}

impl IntoIterator for StrOrList {
    type Item = String;
    type IntoIter = std::vec::IntoIter<String>;

    fn into_iter(self) -> Self::IntoIter {
        match self {
            Self::Single(s) => vec![s].into_iter(),
            Self::Many(v) => v.into_iter(),
        }
    }
}
