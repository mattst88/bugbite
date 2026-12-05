use bugbite::error::python::BugbiteError;
use bugbite::service::redmine;
use bugbite::traits::{RequestSend, WebClient};
use bugbite_python_macros::make_sync;
use pyo3::prelude::*;
use pyo3::types::PyDict;
use pyo3_async_runtimes::tokio::future_into_py;

use crate::args::{ItemId, Variadic};
use crate::traits::ToStr;

use super::ServiceKind;

mod objects;
pub(crate) use objects::*;
mod search;

/// Asynchronous client for interacting with a Redmine instance.
#[pyclass(module = "bugbite.redmine", frozen)]
pub(crate) struct Redmine(redmine::Redmine);

/// Synchronous client for interacting with a Redmine instance.
#[pyclass(module = "bugbite.redmine", frozen)]
pub(crate) struct RedmineSync(redmine::Redmine);

impl TryFrom<redmine::ServiceBuilder> for Redmine {
    type Error = PyErr;

    fn try_from(value: redmine::ServiceBuilder) -> Result<Self, Self::Error> {
        let service = value.build()?;
        Ok(Self(service))
    }
}

#[make_sync(RedmineSync)]
#[pymethods]
impl Redmine {
    /// Create a new service client.
    #[new]
    #[pyo3(signature = (base, *, name=None, key=None, user=None, password=None))]
    pub(crate) fn new(
        base: &str,
        name: Option<&str>,
        key: Option<&str>,
        user: Option<&str>,
        password: Option<&str>,
    ) -> PyResult<Self> {
        let mut builder = redmine::Redmine::builder(base)?;

        if let Some(name) = name {
            builder = builder.name(name);
        }
        if let Some(key) = key {
            builder = builder.key(key);
        }
        if let Some(user) = user {
            builder = builder.user(user);
        }
        if let Some(password) = password {
            builder = builder.password(password);
        }

        let service = builder.build()?;
        Ok(Self(service))
    }

    /// Create a new service client using credentials from environment variables.
    #[staticmethod]
    #[pyo3(signature = (base, *, name=None))]
    pub(crate) fn from_env(base: &str, name: Option<&str>) -> PyResult<Self> {
        let mut builder = redmine::Redmine::builder(base)?;

        if let Some(name) = name {
            builder = builder.name(name);
        }

        let service = builder.from_env()?.build()?;
        Ok(Self(service))
    }

    #[pyo3(signature = (*ids, comments = false))]
    fn get<'py>(
        &self,
        py: Python<'py>,
        ids: Variadic<ItemId>,
        comments: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let ids = Vec::<u64>::try_from(ids)?;
        let request = self.0.get(ids).comments(comments);

        future_into_py(py, async move {
            let issues = request.send().await?;
            Ok(issues.into_iter().map(Issue::from).collect::<Vec<_>>())
        })
    }

    #[pyo3(signature = (**kwds))]
    fn search(&self, kwds: Option<&Bound<'_, PyDict>>) -> PyResult<search::SearchRequest> {
        let mut req: search::SearchRequest = self.0.search().into();

        if let Some(values) = kwds {
            for (key, value) in values {
                match key.to_str()? {
                    "created" => req.created(value.to_str()?)?,
                    "updated" => req.updated(value.to_str()?)?,
                    "closed" => req.closed(value.to_str()?)?,
                    "status" => req.status(value.to_str()?)?,
                    "subject" => req.subject(value.to_str()?)?,
                    kw => {
                        return Err(BugbiteError::new_err(format!(
                            "invalid search parameter: {kw}"
                        )));
                    }
                }
            }
        }

        Ok(req)
    }

    #[getter]
    fn kind(&self) -> ServiceKind {
        self.0.kind().into()
    }
}
