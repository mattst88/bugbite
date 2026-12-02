use bugbite::error::python::BugbiteError;
use bugbite::service::redmine;
use bugbite::traits::RequestSend;
use pyo3::prelude::*;
use pyo3::types::PyDict;

use crate::traits::ToStr;
use crate::utils::tokio;

mod objects;
pub(crate) use objects::*;
mod search;

#[pyclass(module = "bugbite.redmine")]
pub(super) struct Redmine(redmine::Redmine);

impl TryFrom<bugbite::service::redmine::ServiceBuilder> for Redmine {
    type Error = PyErr;

    fn try_from(value: bugbite::service::redmine::ServiceBuilder) -> Result<Self, Self::Error> {
        Ok(Self(value.build()?))
    }
}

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
        Ok(Self(service))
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
        Ok(Self(service))
    }

    #[pyo3(signature = (ids, *, comments=None))]
    fn get(&self, ids: Vec<u64>, comments: Option<bool>) -> PyResult<Vec<Issue>> {
        tokio().block_on(async {
            let issues = self
                .0
                .get(ids)
                .comments(comments.unwrap_or_default())
                .send()
                .await?;
            Ok(issues.into_iter().map(Into::into).collect())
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
}
