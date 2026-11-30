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

    #[pyo3(
        signature = (*ids, comments=false, history=false),
        text_signature = "($self, *ids: int | str | Sequence[int | str], comments: bool = False, history: bool = False)"
    )]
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
