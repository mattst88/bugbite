use std::pin::Pin;
use std::sync::Arc;

use bugbite::service::bugzilla::search;
use bugbite::traits::{Merge, RequestTemplate};
use bugbite_python_macros::sync_methods;
use futures_util::{Stream, StreamExt};
use indexmap::IndexMap;
use pyo3::exceptions::{PyStopAsyncIteration, PyStopIteration};
use pyo3::prelude::*;
use pyo3::types::PyDict;
use pyo3_async_runtimes::tokio::future_into_py;
use tokio::sync::Mutex;

use crate::args::{ExistsOrValues, OneOrMany, Strings};
use crate::kwargs::Kwargs;
use crate::service::bugzilla::{Bug, Bugzilla, BugzillaSync};
use crate::types::RangeOrValue;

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

type ItemStream =
    Pin<Box<dyn Stream<Item = bugbite::Result<bugbite::service::bugzilla::Bug>> + Send>>;

/// Streaming iterator yielding matching bugs from a Bugzilla search query.
///
/// Supports both asynchronous (`async for`) and synchronous (`for`) iteration.
#[pyclass(module = "bugbite.bugzilla", frozen)]
pub(crate) struct SearchIter {
    stream: Arc<Mutex<ItemStream>>,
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
