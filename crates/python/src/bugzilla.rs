use bugbite::error::python::BugbiteError;
use bugbite::service::bugzilla;
use bugbite::traits::{Merge, RequestSend, RequestTemplate};
use pyo3::prelude::*;
use pyo3::types::PyDict;
use pyo3_async_runtimes::tokio::future_into_py;

use crate::args::{ItemId, StrOrList};
use crate::traits::ToStr;

mod objects;
pub(crate) use objects::*;
mod search;

#[pyclass(module = "bugbite.bugzilla")]
pub(super) struct Bugzilla(bugzilla::Bugzilla);

impl TryFrom<bugbite::service::bugzilla::ServiceBuilder> for Bugzilla {
    type Error = PyErr;

    fn try_from(value: bugbite::service::bugzilla::ServiceBuilder) -> Result<Self, Self::Error> {
        Ok(Self(value.build()?))
    }
}

#[pymethods]
impl Bugzilla {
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

    /// Create a new service client using credentials from environment variables.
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
        Ok(Self(service))
    }

    fn comment_get<'py>(&self, py: Python<'py>, ids: Vec<String>) -> PyResult<Bound<'py, PyAny>> {
        let service = self.0.clone();
        future_into_py(py, async move {
            let comments = service.comment_get(ids).send().await?;
            Ok(comments
                .into_iter()
                .map(|x| x.into_iter().map(Into::into).collect())
                .collect::<Vec<Vec<Comment>>>())
        })
    }

    /// Create a new bug.
    ///
    /// Args:
    ///     alias: Unique alias or sequence of aliases for the bug.
    ///     assignee: Login name of the user to assign the bug to.
    ///     blocks: Bug ID(s) that this bug blocks.
    ///     cc: User login name(s) to add to the CC list.
    ///     component: Name of a valid component within the target product.
    ///     depends: Bug ID(s) that this bug depends on.
    ///     description: Initial detailed description (first comment) of the bug.
    ///     groups: Group name(s) to put the bug into.
    ///     keywords: Keyword(s) to attach to the bug.
    ///     os: Operating system (e.g., ``"Linux"``, ``"All"``).
    ///     platform: Hardware platform (e.g., ``"All"``, ``"PC"``).
    ///     priority: Priority level (e.g., ``"Normal"``, ``"High"``).
    ///     product: Name of the product the bug is being filed against.
    ///     qa: Login name of the QA contact for the bug.
    ///     resolution: Initial resolution if creating a closed bug (e.g., ``"FIXED"``).
    ///     see_also: External URL(s) or bug reference(s) to link.
    ///     severity: Severity level (e.g., ``"normal"``, ``"major"``, ``"enhancement"``).
    ///     status: Initial bug status (defaults to the server's default status).
    ///     summary: Brief one-line summary of the bug.
    ///     target: Target milestone for the bug.
    ///     url: URL associated with the bug.
    ///     version: Product version the bug was found in.
    ///     whiteboard: Status whiteboard text.
    ///     template: Load parameters from TOML template file(s).
    ///     **custom_fields: Additional custom fields (e.g., ``cf_foo_bar="..."``).
    ///
    /// Returns:
    ///     The newly created bug ID.
    #[pyo3(
        signature = (
            *,
            alias=None,
            assignee=None,
            blocks=None,
            cc=None,
            component=None,
            depends=None,
            description=None,
            groups=None,
            keywords=None,
            os=None,
            platform=None,
            priority=None,
            product=None,
            qa=None,
            resolution=None,
            see_also=None,
            severity=None,
            status=None,
            summary=None,
            target=None,
            url=None,
            version=None,
            whiteboard=None,
            template=None,
            **custom_fields
        ),
    )]
    #[allow(clippy::too_many_arguments)]
    fn create<'py>(
        &self,
        py: Python<'py>,
        alias: Option<StrOrList>,
        assignee: Option<String>,
        blocks: Option<ItemId>,
        cc: Option<StrOrList>,
        component: Option<String>,
        depends: Option<ItemId>,
        description: Option<String>,
        groups: Option<StrOrList>,
        keywords: Option<StrOrList>,
        os: Option<String>,
        platform: Option<String>,
        priority: Option<String>,
        product: Option<String>,
        qa: Option<String>,
        resolution: Option<String>,
        see_also: Option<StrOrList>,
        severity: Option<String>,
        status: Option<String>,
        summary: Option<String>,
        target: Option<String>,
        url: Option<String>,
        version: Option<String>,
        whiteboard: Option<String>,
        // load params from template(s)
        template: Option<StrOrList>,
        // all other kwargs are custom fields
        custom_fields: Option<&Bound<'_, PyDict>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        // collapse custom fields
        let custom_fields = custom_fields
            .map(|dict| {
                dict.iter()
                    .map(|(k, v)| PyResult::Ok((k.extract()?, v.str()?.to_string())))
                    .collect()
            })
            .transpose()?;

        let params = bugzilla::create::Parameters {
            alias: alias.map(|x| x.into_iter().collect()),
            assignee,
            blocks: blocks.map(|x| x.into_iter().collect()),
            cc: cc.map(|x| x.into_iter().collect()),
            component,
            depends: depends.map(|x| x.into_iter().collect()),
            description,
            groups: groups.map(|x| x.into_iter().collect()),
            keywords: keywords.map(|x| x.into_iter().collect()),
            os,
            platform,
            priority,
            product,
            qa,
            resolution,
            see_also: see_also.map(|x| x.into_iter().collect()),
            severity,
            status,
            summary,
            target,
            url,
            version,
            whiteboard,
            custom_fields,
            ..Default::default()
        };

        let service = self.0.clone();
        future_into_py(py, async move {
            let mut request = service.create();

            // merge attributes from templates
            if let Some(values) = template {
                for value in values {
                    request.load_template(&value)?;
                }
            }

            // function parameters override template
            request.params.merge(params);

            let id = request.send().await?;
            Ok(id)
        })
    }

    #[pyo3(signature = (*ids, comments=false, history=false))]
    fn get<'py>(
        &self,
        py: Python<'py>,
        ids: Vec<ItemId>,
        comments: bool,
        history: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let service = self.0.clone();
        future_into_py(py, async move {
            service
                .get(ids.into_iter().flatten())
                .comments(comments)
                .history(history)
                .send()
                .await
                .map(|bugs| bugs.into_iter().map(Bug::from).collect::<Vec<_>>())
                .map_err(Into::into)
        })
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

    fn version<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let service = self.0.clone();
        future_into_py(py, async move { Ok(service.version().send().await?) })
    }
}
