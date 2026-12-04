use std::num::ParseIntError;

use pyo3::exceptions::PyTypeError;
use pyo3::prelude::*;
use pyo3::types::PyBool;

/// A single item identifier, either numeric (`123`) or string/alias (`"123"`).
pub(crate) enum ItemId {
    /// A numeric ID (e.g., `123`).
    Int(u64),
    /// A string ID or alias (e.g., `"123"` or `"tracker-alias"`).
    Str(String),
}

impl<'a, 'py> FromPyObject<'a, 'py> for ItemId {
    type Error = PyErr;

    fn extract(ob: Borrowed<'a, 'py, PyAny>) -> PyResult<Self> {
        if ob.is_instance_of::<PyBool>() {
            return Err(PyTypeError::new_err("item ID cannot be a bool"));
        }
        if let Ok(id) = ob.extract::<u64>() {
            Ok(Self::Int(id))
        } else if let Ok(id) = ob.extract::<String>() {
            Ok(Self::Str(id))
        } else {
            Err(PyTypeError::new_err("item ID must be an int or str"))
        }
    }
}

impl From<ItemId> for String {
    fn from(value: ItemId) -> Self {
        match value {
            ItemId::Int(id) => id.to_string(),
            ItemId::Str(id) => id,
        }
    }
}

impl TryFrom<ItemId> for u64 {
    type Error = ParseIntError;

    fn try_from(value: ItemId) -> Result<Self, Self::Error> {
        match value {
            ItemId::Int(id) => Ok(id),
            ItemId::Str(id) => id.parse(),
        }
    }
}

/// A single item identifier or sequence of identifiers.
///
/// Supports numeric IDs (`123`), string IDs/aliases (`"123"` or `"tracker-alias"`),
/// or homogeneous/mixed sequences of either (`[123, 456]`, `["123", "456"]`, or `[123, "456"]`).
#[derive(FromPyObject)]
pub(crate) enum ItemIds {
    /// A single identifier (`123` or `"123"`).
    Single(ItemId),
    /// A sequence of identifiers (`[123, "456"]`).
    Multiple(Vec<ItemId>),
}

impl From<ItemIds> for Vec<String> {
    fn from(value: ItemIds) -> Self {
        match value {
            ItemIds::Single(id) => vec![id.into()],
            ItemIds::Multiple(ids) => ids.into_iter().map(Into::into).collect(),
        }
    }
}

impl IntoIterator for ItemIds {
    type Item = String;
    type IntoIter = std::vec::IntoIter<String>;

    fn into_iter(self) -> Self::IntoIter {
        Vec::<String>::from(self).into_iter()
    }
}

impl TryFrom<ItemIds> for Vec<u64> {
    type Error = ParseIntError;

    fn try_from(value: ItemIds) -> Result<Self, Self::Error> {
        match value {
            ItemIds::Single(id) => Ok(vec![id.try_into()?]),
            ItemIds::Multiple(ids) => ids.into_iter().map(TryInto::try_into).collect(),
        }
    }
}

/// Accepts either a single string or a sequence of strings from Python.
#[derive(FromPyObject)]
pub(crate) enum StrOrList {
    /// A single string (e.g., `"open"`).
    Single(String),
    /// A sequence of strings (e.g., `["open", "closed"]`).
    Multiple(Vec<String>),
}

impl From<StrOrList> for Vec<String> {
    fn from(value: StrOrList) -> Self {
        match value {
            StrOrList::Single(s) => vec![s],
            StrOrList::Multiple(v) => v,
        }
    }
}

impl IntoIterator for StrOrList {
    type Item = String;
    type IntoIter = std::vec::IntoIter<String>;

    fn into_iter(self) -> Self::IntoIter {
        Vec::from(self).into_iter()
    }
}
