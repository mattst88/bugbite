use bugbite::error::python::BugbiteError;
use bugbite::service::redmine;
use bugbite::traits::RequestSend;
use bugbite_python_macros::make_sync;
use itertools::Itertools;
use pyo3::prelude::*;
use pyo3::types::PyDict;
use pyo3_async_runtimes::tokio::future_into_py;

use crate::args::ItemIds;
use crate::traits::ToStr;

mod objects;
pub(crate) use objects::*;
mod search;

/// Asynchronous client for interacting with a Redmine instance.
#[pyclass(module = "bugbite.redmine")]
pub(crate) struct Redmine {
    service: redmine::Redmine,
}

/// Synchronous client for interacting with a Redmine instance.
#[pyclass(module = "bugbite.redmine")]
pub(crate) struct RedmineSync {
    service: redmine::Redmine,
}

impl TryFrom<bugbite::service::redmine::ServiceBuilder> for Redmine {
    type Error = PyErr;

    fn try_from(value: bugbite::service::redmine::ServiceBuilder) -> Result<Self, Self::Error> {
        let service = value.build()?;
        Ok(Self { service })
    }
}

#[make_sync(RedmineSync)]
#[pymethods]
impl Redmine {
    /// Create a new service client.
    #[new]
    #[pyo3(signature = (base, *, name=None, key=None, user=None, password=None))]
    fn new(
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
        Ok(Self { service })
    }

    /// Create a new service client using credentials from environment variables.
    #[classmethod]
    #[pyo3(signature = (base, *, name=None))]
    fn from_env(
        _cls: &Bound<'_, pyo3::types::PyType>,
        base: &str,
        name: Option<&str>,
    ) -> PyResult<Self> {
        let mut builder = redmine::Redmine::builder(base)?;

        if let Some(name) = name {
            builder = builder.name(name);
        }

        let service = builder.from_env()?.build()?;
        Ok(Self { service })
    }

    #[pyo3(signature = (*ids, comments=false))]
    fn get<'py>(
        &self,
        py: Python<'py>,
        ids: Vec<ItemIds>,
        comments: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let ids: Vec<u64> = ids
            .into_iter()
            .map(Vec::<u64>::try_from)
            .flatten_ok()
            .try_collect()?;

        let service = self.service.clone();
        future_into_py(py, async move {
            service
                .get(ids)
                .comments(comments)
                .send()
                .await
                .map(|x| x.into_iter().map(Issue::from).collect::<Vec<_>>())
                .map_err(Into::into)
        })
    }

    #[pyo3(signature = (**kwds))]
    fn search(&self, kwds: Option<&Bound<'_, PyDict>>) -> PyResult<search::SearchRequest> {
        let mut req: search::SearchRequest = self.service.search().into();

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
}
