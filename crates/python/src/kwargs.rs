use indexmap::IndexMap;
use pyo3::exceptions::PyTypeError;
use pyo3::prelude::*;
use pyo3::types::PyDict;

/// Helper for extracting typed keyword arguments from a Python `**kwargs` dict
/// while tracking unconsumed keys (such as dynamic custom fields).
#[derive(Default)]
pub(crate) struct Kwargs<'py> {
    remaining: Option<Bound<'py, PyDict>>,
}

impl<'py> Kwargs<'py> {
    /// Creates a `Kwargs` extractor from a Python `PyDict` by taking a shallow copy.
    pub(crate) fn new(dict: &Bound<'py, PyDict>) -> PyResult<Self> {
        Ok(Self {
            remaining: Some(dict.copy()?),
        })
    }

    /// Removes `key` from the dictionary if present and extracts it as `T`.
    pub(crate) fn take<T>(&mut self, key: &str) -> PyResult<Option<T>>
    where
        for<'a> T: FromPyObject<'a, 'py>,
    {
        let Some(dict) = &self.remaining else {
            return Ok(None);
        };
        match dict.get_item(key)? {
            Some(val) => {
                dict.del_item(key)?;
                Ok(Some(val.extract::<T>().map_err(Into::into)?))
            }
            None => Ok(None),
        }
    }

    /// Extract all remaining keyword arguments whose names start with `prefix`.
    pub(crate) fn take_prefixed<T>(&mut self, prefix: &str) -> PyResult<Option<IndexMap<String, T>>>
    where
        T: for<'a> FromPyObject<'a, 'py>,
    {
        let keys: Vec<String> = match &self.remaining {
            Some(dict) => dict
                .keys()
                .iter()
                .filter_map(|k| k.extract::<String>().ok())
                .filter(|k| k.starts_with(prefix))
                .collect(),
            None => return Ok(None),
        };

        if keys.is_empty() {
            return Ok(None);
        }

        let mut matched = IndexMap::with_capacity(keys.len());
        for key in keys {
            if let Some(val) = self.take::<T>(&key)? {
                matched.insert(key, val);
            }
        }

        Ok(Some(matched))
    }

    /// Consumes the helper and returns any unconsumed entries as a `PyDict`,
    /// or `None` if all keys were extracted.
    pub(crate) fn into_remaining(self) -> Option<Bound<'py, PyDict>> {
        self.remaining.filter(|d| !d.is_empty())
    }

    /// Consumes leftover entries and converts keys and values to `(String, String)`.
    pub(crate) fn into_string_map(self) -> PyResult<Option<IndexMap<String, String>>> {
        self.into_remaining()
            .map(|dict| {
                dict.iter()
                    .map(|(k, v)| Ok((k.extract::<String>()?, v.str()?.to_string())))
                    .collect()
            })
            .transpose()
    }

    /// Consumes the helper and raises a Python `TypeError` if any unconsumed
    /// keyword arguments remain.
    pub(crate) fn ensure_empty(self) -> PyResult<()> {
        if let Some(dict) = self.into_remaining() {
            let keys: Vec<String> = dict.keys().extract()?;
            return Err(PyTypeError::new_err(format!(
                "unexpected keyword argument(s): {}",
                keys.join(", ")
            )));
        }
        Ok(())
    }
}

impl<'py> TryFrom<&Bound<'py, PyDict>> for Kwargs<'py> {
    type Error = PyErr;

    fn try_from(dict: &Bound<'py, PyDict>) -> PyResult<Self> {
        Self::new(dict)
    }
}

impl<'py> TryFrom<Option<&Bound<'py, PyDict>>> for Kwargs<'py> {
    type Error = PyErr;

    fn try_from(kwargs: Option<&Bound<'py, PyDict>>) -> PyResult<Self> {
        match kwargs {
            Some(dict) => Self::new(dict),
            None => Ok(Self::default()),
        }
    }
}
