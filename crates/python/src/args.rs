use std::num::ParseIntError;

use pyo3::exceptions::PyTypeError;
use pyo3::prelude::*;
use pyo3::types::PyBool;

/// A single item identifier, either numeric (`123`) or string/alias (`"123"`).
pub(crate) enum SingleItemId {
    /// A numeric ID (e.g., `123`).
    Int(u64),
    /// A string ID or alias (e.g., `"123"` or `"tracker-alias"`).
    Str(String),
}

impl<'a, 'py> FromPyObject<'a, 'py> for SingleItemId {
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

impl From<SingleItemId> for String {
    fn from(value: SingleItemId) -> Self {
        match value {
            SingleItemId::Int(id) => id.to_string(),
            SingleItemId::Str(id) => id,
        }
    }
}

impl TryFrom<SingleItemId> for u64 {
    type Error = ParseIntError;

    fn try_from(value: SingleItemId) -> Result<Self, Self::Error> {
        match value {
            SingleItemId::Int(id) => Ok(id),
            SingleItemId::Str(id) => id.parse(),
        }
    }
}

/// A single item identifier or sequence of identifiers.
///
/// Supports numeric IDs (`123`), string IDs/aliases (`"123"` or `"tracker-alias"`),
/// or homogeneous/mixed sequences of either (`[123, 456]`, `["123", "456"]`, or `[123, "456"]`).
#[derive(FromPyObject)]
pub(crate) enum ItemId {
    /// A single identifier (`123` or `"123"`).
    Single(SingleItemId),
    /// A sequence of identifiers (`[123, "456"]`).
    Multiple(Vec<SingleItemId>),
}

impl From<ItemId> for Vec<String> {
    fn from(value: ItemId) -> Self {
        match value {
            ItemId::Single(id) => vec![id.into()],
            ItemId::Multiple(ids) => ids.into_iter().map(Into::into).collect(),
        }
    }
}

impl IntoIterator for ItemId {
    type Item = String;
    type IntoIter = std::vec::IntoIter<String>;

    fn into_iter(self) -> Self::IntoIter {
        Vec::<String>::from(self).into_iter()
    }
}

impl TryFrom<ItemId> for Vec<u64> {
    type Error = ParseIntError;

    fn try_from(value: ItemId) -> Result<Self, Self::Error> {
        match value {
            ItemId::Single(id) => Ok(vec![id.try_into()?]),
            ItemId::Multiple(ids) => ids.into_iter().map(TryInto::try_into).collect(),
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
