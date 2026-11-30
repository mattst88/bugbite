use bugbite::error::python::BugbiteError;
use bugbite::service::bugzilla;
use bugbite::traits::RequestSend;
use pyo3::prelude::*;
use pyo3::types::PyDict;
use pyo3_async_runtimes::tokio::future_into_py;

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
    #[new]
    fn new(base: &str) -> PyResult<Self> {
        let service = bugzilla::Bugzilla::new(base)?;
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
    ///     product: Name of the product the bug is being filed against.
    ///     component: Name of a valid component within the target product.
    ///     summary: Brief one-line summary of the bug.
    ///     version: Product version the bug was found in.
    ///     description: Initial detailed description (first comment) of the bug.
    ///     assignee: Login name of the user to assign the bug to.
    ///     qa: Login name of the QA contact for the bug.
    ///     priority: Priority level (e.g., ``"Normal"``, ``"High"``).
    ///     severity: Severity level (e.g., ``"normal"``, ``"major"``, ``"enhancement"``).
    ///     status: Initial bug status (defaults to the server's default status).
    ///     platform: Hardware platform (e.g., ``"All"``, ``"PC"``).
    ///     os: Operating system (e.g., ``"Linux"``, ``"All"``).
    ///     alias: Unique alias or sequence of aliases for the bug.
    ///     blocks: Bug ID(s) that this bug blocks.
    ///     depends: Bug ID(s) that this bug depends on.
    ///     cc: User login name(s) to add to the CC list.
    ///     keywords: Keyword(s) to attach to the bug.
    ///     see_also: External URL(s) or bug reference(s) to link.
    ///     url: URL associated with the bug.
    ///     whiteboard: Status whiteboard text.
    ///     **fields: Additional custom Bugzilla fields (e.g., ``cf_foo_bar="..."``).
    ///
    /// Returns:
    ///     The newly created bug ID.
    #[pyo3(
        signature = (
            *,
            product=None,
            component=None,
            summary=None,
            version=None,
            description=None,
            assignee=None,
            qa=None,
            priority=None,
            severity=None,
            status=None,
            platform=None,
            os=None,
            alias=None,
            blocks=None,
            depends=None,
            cc=None,
            keywords=None,
            see_also=None,
            url=None,
            whiteboard=None,
            **fields
        ),
    )]
    #[allow(clippy::too_many_arguments)]
    fn create<'py>(
        &self,
        py: Python<'py>,
        product: Option<String>,
        component: Option<String>,
        summary: Option<String>,
        version: Option<String>,
        description: Option<String>,
        assignee: Option<String>,
        qa: Option<String>,
        priority: Option<String>,
        severity: Option<String>,
        status: Option<String>,
        platform: Option<String>,
        os: Option<String>,
        alias: Option<StrOrList>,
        blocks: Option<BugIdArg>,
        depends: Option<BugIdArg>,
        cc: Option<StrOrList>,
        keywords: Option<StrOrList>,
        see_also: Option<StrOrList>,
        url: Option<String>,
        whiteboard: Option<String>,
        fields: Option<&Bound<'_, PyDict>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        // collapse custom fields
        let custom_fields = fields
            .map(|dict| {
                dict.iter()
                    .map(|(k, v)| PyResult::Ok((k.extract()?, v.str()?.to_string())))
                    .collect()
            })
            .transpose()?;

        let params = bugzilla::create::Parameters {
            product,
            component,
            summary,
            version,
            description,
            assignee,
            qa,
            priority,
            severity,
            status,
            platform,
            os,
            alias: alias.map(|x| x.into_iter().collect()),
            blocks: blocks.map(|x| x.into_iter().collect()),
            depends: depends.map(|x| x.into_iter().collect()),
            cc: cc.map(|x| x.into_iter().collect()),
            keywords: keywords.map(|x| x.into_iter().collect()),
            see_also: see_also.map(|x| x.into_iter().collect()),
            url,
            whiteboard,
            custom_fields,
            ..Default::default()
        };

        let service = self.0.clone();
        future_into_py(py, async move {
            let mut req = service.create();
            req.params = params;
            let id = req.send().await?;
            Ok(id)
        })
    }

    #[pyo3(signature = (*ids, comments=false, history=false))]
    fn get<'py>(
        &self,
        py: Python<'py>,
        ids: Vec<BugIdArg>,
        comments: bool,
        history: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        // convert IDs into list of strings
        let mut bug_ids = Vec::new();
        for item in ids {
            item.extend_into(&mut bug_ids);
        }

        let service = self.0.clone();
        future_into_py(py, async move {
            service
                .get(bug_ids)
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
