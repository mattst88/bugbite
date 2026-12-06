use std::pin::Pin;
use std::str::FromStr;
use std::sync::Arc;

use bugbite::service::bugzilla::search;
use bugbite::traits::{Merge, RequestTemplate};
use bugbite_python_macros::sync_methods;
use futures_util::{Stream, StreamExt};
use indexmap::IndexMap;
use pyo3::exceptions::{PyStopAsyncIteration, PyStopIteration, PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::PyDict;
use pyo3_async_runtimes::tokio::future_into_py;
use tokio::sync::Mutex;

use crate::args::{OneOrMany, Strings};
use crate::kwargs::Kwargs;
use crate::service::bugzilla::{Bug, Bugzilla, BugzillaSync};

/// Wrapper for `search::RangeOrValue` that extracts single values or range strings.
struct RangeOrValue<T: Eq>(search::RangeOrValue<T>);

impl<'a, 'py, T> FromPyObject<'a, 'py> for RangeOrValue<T>
where
    T: Eq,
    for<'b> T: FromPyObject<'b, 'py>,
    search::RangeOrValue<T>: FromStr,
    <search::RangeOrValue<T> as FromStr>::Err: std::fmt::Display,
{
    type Error = PyErr;

    fn extract(ob: Borrowed<'a, 'py, PyAny>) -> Result<Self, Self::Error> {
        if let Ok(val) = ob.extract::<T>() {
            Ok(Self(search::RangeOrValue::Value(val)))
        } else if let Ok(s) = ob.extract::<String>() {
            let parsed = s
                .parse()
                .map_err(|e| PyValueError::new_err(format!("{e}")))?;
            Ok(Self(parsed))
        } else {
            Err(PyTypeError::new_err("expected an integer or range string"))
        }
    }
}

impl<T: Eq> From<RangeOrValue<T>> for search::RangeOrValue<T> {
    fn from(val: RangeOrValue<T>) -> Self {
        val.0
    }
}

/// Wrapper for `search::ExistsOrValues` that maps Python `None` to unset field matching
/// and extracts single values or sequences into `Values`.
struct ExistsOrValues<T>(search::ExistsOrValues<T>);

impl<'a, 'py, T> FromPyObject<'a, 'py> for ExistsOrValues<T>
where
    for<'b> T: FromPyObject<'b, 'py>,
{
    type Error = PyErr;

    fn extract(ob: Borrowed<'a, 'py, PyAny>) -> Result<Self, Self::Error> {
        if ob.is_none() {
            Ok(Self(search::ExistsOrValues::Exists(false)))
        } else {
            let values: OneOrMany<T> = ob.extract()?;
            Ok(Self(search::ExistsOrValues::Values(values.into())))
        }
    }
}

impl<T, U> From<ExistsOrValues<T>> for search::ExistsOrValues<U>
where
    U: From<T>,
{
    fn from(val: ExistsOrValues<T>) -> Self {
        match val.0 {
            search::ExistsOrValues::Exists(exists) => search::ExistsOrValues::Exists(exists),
            search::ExistsOrValues::Values(values) => {
                search::ExistsOrValues::Values(values.into_iter().map(Into::into).collect())
            }
        }
    }
}

/// Python wrapper for `search::Match` (also accepts plain strings via `FromPyObject`).
struct Match(search::Match);

impl<'a, 'py> FromPyObject<'a, 'py> for Match {
    type Error = PyErr;

    fn extract(ob: Borrowed<'a, 'py, PyAny>) -> Result<Self, Self::Error> {
        let value: String = ob.extract()?;
        Ok(Self(search::Match::from(value)))
    }
}

impl From<Match> for search::Match {
    fn from(m: Match) -> Self {
        m.0
    }
}

struct Params {
    ids: Option<OneOrMany<RangeOrValue<i64>>>,
    summary: Option<OneOrMany<Match>>,
    custom_fields: Option<IndexMap<String, ExistsOrValues<Match>>>,
}

impl<'py> TryFrom<Kwargs<'py>> for Params {
    type Error = PyErr;

    fn try_from(mut kw: Kwargs<'py>) -> PyResult<Self> {
        let params = Self {
            ids: kw.take("id")?,
            summary: kw.take("summary")?,
            custom_fields: kw.take_prefixed("cf_")?,
        };

        kw.ensure_empty()?;

        Ok(params)
    }
}

impl Merge<Params> for search::Parameters {
    fn merge(&mut self, other: Params) {
        let params = Self {
            ids: other.ids.map(|ids| {
                Vec::<search::RangeOrValue<i64>>::from(ids)
                    .into_iter()
                    .map(|r| search::ExistsOrValues::Values(vec![r]))
                    .collect()
            }),
            summary: other.summary.map(Into::into),
            custom_fields: other
                .custom_fields
                .map(|fields| fields.into_iter().map(|(k, v)| (k, v.into())).collect()),
            ..Default::default()
        };

        self.merge(params)
    }
}

type BugStream =
    Pin<Box<dyn Stream<Item = bugbite::Result<bugbite::service::bugzilla::Bug>> + Send>>;

/// Streaming iterator yielding matching bugs from a Bugzilla search query.
///
/// Supports both asynchronous (`async for`) and synchronous (`for`) iteration.
#[pyclass(module = "bugbite.bugzilla", frozen)]
pub(crate) struct SearchIter {
    stream: Arc<Mutex<BugStream>>,
}

#[pymethods]
impl SearchIter {
    fn __aiter__(slf: PyRef<'_, Self>) -> PyRef<'_, Self> {
        slf
    }

    fn __anext__<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let stream = Arc::clone(&self.stream);
        future_into_py(py, async move {
            let mut guard = stream.lock().await;
            match guard.next().await {
                Some(Ok(bug)) => Ok(Bug::from(bug)),
                Some(Err(err)) => Err(err.into()),
                None => Err(PyStopAsyncIteration::new_err(())),
            }
        })
    }

    fn __iter__(slf: PyRef<'_, Self>) -> PyRef<'_, Self> {
        slf
    }

    fn __next__(&self, py: Python<'_>) -> PyResult<Bug> {
        let stream = Arc::clone(&self.stream);
        py.detach(|| {
            pyo3_async_runtimes::tokio::get_runtime().block_on(async move {
                let mut guard = stream.lock().await;
                match guard.next().await {
                    Some(Ok(bug)) => Ok(Bug::from(bug)),
                    Some(Err(err)) => Err(err.into()),
                    None => Err(PyStopIteration::new_err(())),
                }
            })
        })
    }
}

#[sync_methods(BugzillaSync)]
#[pymethods]
impl Bugzilla {
    /// Search for bugs matching the given query parameters.
    ///
    /// Args:
    ///     id: Bug ID, range string (e.g. ``"100..200"``), or sequence of IDs/ranges.
    ///     summary: Substring or match expression, or a sequence of expressions
    ///         combined with logical ``AND``.
    ///     **kwargs: Custom fields prefixed with ``cf_`` accepting a string,
    ///         a sequence of strings, or ``None`` to match unset fields.
    ///
    /// Returns:
    ///     SearchIter: A streaming iterator yielding matching :class:`Bug` objects
    ///     that supports both ``async for`` and synchronous ``for`` iteration.
    #[pyo3(signature = (**kwargs))]
    fn search(&self, kwargs: Option<&Bound<'_, PyDict>>) -> PyResult<SearchIter> {
        let mut kwargs = Kwargs::try_from(kwargs)?;
        let template: Option<Strings> = kwargs.take("template")?;
        let params = Params::try_from(kwargs)?;

        let mut request = self.0.search();

        // merge attributes from templates
        if let Some(values) = template {
            for value in values {
                request.load_template(&value)?;
            }
        }

        // function parameters override template
        request.params.merge(params);

        Ok(SearchIter {
            stream: Arc::new(Mutex::new(Box::pin(request.stream()))),
        })
    }
}
