use bugbite::error::python::BugbiteError;
use bugbite::service::bugzilla;
use bugbite::traits::RequestSend;
use bugbite_python_macros::make_sync;
use pyo3::prelude::*;
use pyo3::types::PyDict;
use pyo3_async_runtimes::tokio::future_into_py;

use crate::args::{ItemId, Variadic};
use crate::traits::ToStr;

mod objects;
pub(crate) use objects::*;
pub(crate) mod requests;
mod search;

/// Asynchronous client for interacting with a Bugzilla instance.
#[pyclass(module = "bugbite.bugzilla", frozen)]
pub(crate) struct Bugzilla {
    service: bugzilla::Bugzilla,
}

/// Synchronous client for interacting with a Bugzilla instance.
#[pyclass(module = "bugbite.bugzilla", frozen)]
pub(crate) struct BugzillaSync {
    service: bugzilla::Bugzilla,
}

impl TryFrom<bugbite::service::bugzilla::ServiceBuilder> for Bugzilla {
    type Error = PyErr;

    fn try_from(value: bugbite::service::bugzilla::ServiceBuilder) -> Result<Self, Self::Error> {
        let service = value.build()?;
        Ok(Self { service })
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
    fn new(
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
        Ok(Self { service })
    }

    /// Create a new Bugzilla client using credentials from environment variables.
    ///
    /// Args:
    ///     base (str): Base URL of the Bugzilla instance (e.g., ``"https://example.com"``).
    ///     name (str, optional): Connection profile name used to namespace environment variables.
    ///
    /// Returns:
    ///     Bugzilla: Configured Bugzilla service client.
    #[classmethod]
    #[pyo3(signature = (base, *, name=None))]
    fn from_env(
        _cls: &Bound<'_, pyo3::types::PyType>,
        base: &str,
        name: Option<&str>,
    ) -> PyResult<Self> {
        let mut builder = bugzilla::Bugzilla::builder(base)?;

        if let Some(name) = name {
            builder = builder.name(name);
        }

        let service = builder.from_env()?.build()?;
        Ok(Self { service })
    }

    /// Retrieve comments for one or more bugs.
    ///
    /// Args:
    ///     *ids (int | str | list[int | str]): Bug ID(s) or alias(es) whose comments to retrieve.
    ///
    /// Returns:
    ///     list[list[Comment]]: Lists of comments corresponding to each requested bug.
    #[pyo3(signature = (*ids))]
    fn comment_get<'py>(
        &self,
        py: Python<'py>,
        ids: Variadic<ItemId>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let request = self.service.comment_get(ids);

        future_into_py(py, async move {
            let comments = request.send().await?;
            Ok(comments
                .into_iter()
                .map(|x| x.into_iter().map(Into::into).collect())
                .collect::<Vec<Vec<Comment>>>())
        })
    }

    /// Create a new bug.
    ///
    /// Args:
    ///     alias (str | list[str], optional): Unique alias or sequence of aliases for the bug.
    ///     assignee (str, optional): Login name of the user to assign the bug to.
    ///     blocks (int | list[int], optional): Bug ID(s) that this bug blocks.
    ///     cc (str | list[str], optional): User login name(s) to add to the CC list.
    ///     component (str, optional): Name of a valid component within the target product.
    ///     depends (int | list[int], optional): Bug ID(s) that this bug depends on.
    ///     description (str, optional): Initial detailed description (first comment) of the bug.
    ///     groups (str | list[str], optional): Group name(s) to put the bug into.
    ///     keywords (str | list[str], optional): Keyword(s) to attach to the bug.
    ///     os (str, optional): Operating system (e.g. ``"Linux"``, ``"All"``).
    ///     platform (str, optional): Hardware platform (e.g. ``"All"``, ``"PC"``).
    ///     priority (str, optional): Priority level (e.g. ``"Normal"``, ``"High"``).
    ///     product (str, optional): Name of the product the bug is being filed against.
    ///     qa (str, optional): Login name of the QA contact for the bug.
    ///     resolution (str, optional): Initial resolution if creating a closed bug (e.g. ``"FIXED"``).
    ///     see_also (str | list[str], optional): External URL(s) or bug reference(s) to link.
    ///     severity (str, optional): Severity level (e.g. ``"normal"``, ``"major"``, ``"enhancement"``).
    ///     status (str, optional): Initial bug status (defaults to the server's default status).
    ///     summary (str, optional): Brief one-line summary of the bug.
    ///     target (str, optional): Target milestone for the bug.
    ///     url (str, optional): URL associated with the bug.
    ///     version (str, optional): Product version the bug was found in.
    ///     whiteboard (str, optional): Status whiteboard text.
    ///     template (str | list[str], optional): Load parameters from TOML template file(s).
    ///     **custom_fields (Any): Additional custom fields (e.g. ``cf_foo_bar="..."``).
    ///
    /// Returns:
    ///     int: The newly created bug ID.
    #[pyo3(signature = (**kwargs))]
    fn create<'py>(
        &self,
        py: Python<'py>,
        kwargs: Option<&Bound<'py, PyDict>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let fut = requests::create::send(&self.service, kwargs)?;
        future_into_py(py, fut)
    }

    /// Fetch one or more bugs by ID or alias.
    ///
    /// Args:
    ///     *ids (int | str | list[int | str]): Bug ID(s) or alias(es) to retrieve.
    ///     comments (bool, optional): Include bug comments in the response. Defaults to ``False``.
    ///     history (bool, optional): Include bug change history in the response. Defaults to ``False``.
    ///
    /// Returns:
    ///     list[Bug]: Matching bug objects.
    #[pyo3(signature = (*ids, comments=false, history=false))]
    fn get<'py>(
        &self,
        py: Python<'py>,
        ids: Variadic<ItemId>,
        comments: bool,
        history: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let request = self.service.get(ids).comments(comments).history(history);

        future_into_py(py, async move {
            let bugs = request.send().await?;
            Ok(bugs.into_iter().map(Bug::from).collect::<Vec<_>>())
        })
    }

    #[pyo3(signature = (**kwds))]
    fn search(&self, kwds: Option<&Bound<'_, PyDict>>) -> PyResult<search::SearchRequest> {
        let mut req: search::SearchRequest = self.service.search().into();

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

    /// Update bug(s).
    ///
    /// Args:
    ///     alias (str | list[str], optional): Unique alias or sequence of aliases for the bug.
    ///     assignee (str, optional): Login name of the user to assign the bug to.
    ///     blocks (int | list[int], optional): Bug ID(s) that this bug blocks.
    ///     cc (str | list[str], optional): User login name(s) to add to the CC list.
    ///     comment (str, optional): Comment to add to the bug.
    ///     comment_is_private (bool, optional): Enable/disable comment privacy.
    ///     component (str, optional): Name of a valid component within the target product.
    ///     depends (int | list[int], optional): Bug ID(s) that this bug depends on.
    ///     duplicate_of (int, optional): Bug ID that this bug is a duplicate of.
    ///     description (str, optional): Initial detailed description (first comment) of the bug.
    ///     groups (str | list[str], optional): Group name(s) to put the bug into.
    ///     keywords (str | list[str], optional): Keyword(s) to attach to the bug.
    ///     os (str, optional): Operating system (e.g. ``"Linux"``, ``"All"``).
    ///     platform (str, optional): Hardware platform (e.g. ``"All"``, ``"PC"``).
    ///     priority (str, optional): Priority level (e.g. ``"Normal"``, ``"High"``).
    ///     product (str, optional): Name of the product the bug is being filed against.
    ///     qa (str, optional): Login name of the QA contact for the bug.
    ///     resolution (str, optional): Initial resolution if creating a closed bug (e.g. ``"FIXED"``).
    ///     see_also (str | list[str], optional): External URL(s) or bug reference(s) to link.
    ///     severity (str, optional): Severity level (e.g. ``"normal"``, ``"major"``, ``"enhancement"``).
    ///     status (str, optional): Initial bug status (defaults to the server's default status).
    ///     summary (str, optional): Brief one-line summary of the bug.
    ///     target (str, optional): Target milestone for the bug.
    ///     url (str, optional): URL associated with the bug.
    ///     version (str, optional): Product version the bug was found in.
    ///     whiteboard (str, optional): Status whiteboard text.
    ///     template (str | list[str], optional): Load parameters from TOML template file(s).
    ///     **custom_fields (Any): Additional custom fields (e.g. ``cf_foo_bar="..."``).
    ///
    /// Returns:
    ///     int: The newly created bug ID.
    #[pyo3(signature = (*ids, **kwargs))]
    fn update<'py>(
        &self,
        py: Python<'py>,
        ids: Variadic<ItemId>,
        kwargs: Option<&Bound<'py, PyDict>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let fut = requests::update::send(&self.service, ids, kwargs)?;
        future_into_py(py, fut)
    }

    /// Retrieve the Bugzilla server version.
    ///
    /// Returns:
    ///     str: Bugzilla server version string.
    fn version<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let request = self.service.version();
        future_into_py(py, async move { Ok(request.send().await?) })
    }
}
