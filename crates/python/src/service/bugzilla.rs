use bugbite::error::python::BugbiteError;
use bugbite::service::{ServiceKind, bugzilla};
use bugbite::traits::WebClient;
use bugbite_python_macros::make_sync;
use pyo3::prelude::*;
use pyo3::types::PyDict;

use crate::traits::ToStr;

mod objects;
pub(crate) use objects::*;
pub(crate) mod requests;
mod search;

/// Asynchronous client for interacting with a Bugzilla instance.
#[pyclass(module = "bugbite.bugzilla", frozen)]
pub(crate) struct Bugzilla(bugzilla::Bugzilla);

/// Synchronous client for interacting with a Bugzilla instance.
#[pyclass(module = "bugbite.bugzilla", frozen)]
pub(crate) struct BugzillaSync(bugzilla::Bugzilla);

impl TryFrom<bugzilla::ServiceBuilder> for Bugzilla {
    type Error = PyErr;

    fn try_from(value: bugzilla::ServiceBuilder) -> Result<Self, Self::Error> {
        let service = value.build()?;
        Ok(Self(service))
    }
}

#[make_sync(BugzillaSync)]
#[pymethods]
impl Bugzilla {
    /// Create a new Bugzilla client.
    ///
    /// Args:
    ///     base (str): Base URL of the Bugzilla instance (e.g., ``"https://example.com"``).
    ///     name (str, optional): Connection profile name used to load stored configuration or credentials.
    ///     key (str, optional): Bugzilla API key for authentication.
    ///     user (str, optional): Bugzilla login username for password-based authentication.
    ///     password (str, optional): Bugzilla password for password-based authentication.
    #[new]
    #[pyo3(signature = (base, *, name=None, key=None, user=None, password=None))]
    pub(crate) fn new(
        base: &str,
        name: Option<&str>,
        key: Option<&str>,
        user: Option<&str>,
        password: Option<&str>,
    ) -> PyResult<Self> {
        let mut builder = bugzilla::Bugzilla::builder(base)?;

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

    /// Create a new Bugzilla client using credentials from environment variables.
    ///
    /// Args:
    ///     base (str): Base URL of the Bugzilla instance (e.g., ``"https://example.com"``).
    ///     name (str, optional): Connection profile name used to namespace environment variables.
    ///
    /// Returns:
    ///     Bugzilla: Configured Bugzilla service client.
    #[staticmethod]
    #[pyo3(signature = (base, *, name=None))]
    pub(crate) fn from_env(base: &str, name: Option<&str>) -> PyResult<Self> {
        let mut builder = bugzilla::Bugzilla::builder(base)?;

        if let Some(name) = name {
            builder = builder.name(name);
        }

        let service = builder.from_env()?.build()?;
        Ok(Self(service))
    }

    #[pyo3(signature = (**kwds))]
    fn search(&self, kwds: Option<&Bound<'_, PyDict>>) -> PyResult<search::SearchRequest> {
        let mut req: search::SearchRequest = self.0.search().into();

        if let Some(values) = kwds {
            for (key, value) in values {
                match key.to_str()? {
                    "alias" => req.alias(value)?,
                    "cc" => req.cc(value)?,
                    "changed" => req.changed(value.to_str()?)?,
                    "created" => req.created(value.to_str()?)?,
                    "updated" => req.updated(value.to_str()?)?,
                    "closed" => req.closed(value.to_str()?)?,
                    "status" => req.status(value)?,
                    "summary" => req.summary(value.to_str()?)?,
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
        self.0.kind()
    }
}

#[pymodule]
#[pyo3(name = "bugzilla")]
pub(crate) mod ext {
    use super::*;

    #[pymodule_export]
    use self::{Bug, Bugzilla, BugzillaSync, Change, Comment, Event};

    #[pymodule_export]
    use requests::update::{BugChange, FieldChange};

    #[pymodule_init]
    fn init(m: &Bound<'_, PyModule>) -> PyResult<()> {
        crate::register_submodule(m)
    }
}
