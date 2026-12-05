use bugbite::service::redmine;
use derive_more::Display;
use pyo3::prelude::*;

use crate::types::PyTimestamp;

#[pyclass(module = "bugbite.redmine", frozen, eq, str)]
#[derive(Debug, PartialEq, Eq, Display)]
pub(crate) struct Issue(redmine::Issue);

#[pymethods]
impl Issue {
    #[getter]
    fn id(&self) -> u64 {
        self.0.id
    }

    #[getter]
    fn subject(&self) -> Option<&str> {
        self.0.subject.as_deref()
    }

    #[getter]
    fn description(&self) -> Option<&str> {
        self.0.comments.first().map(|x| x.text.as_str())
    }

    #[getter]
    fn priority(&self) -> Option<&str> {
        self.0.priority.as_deref()
    }

    #[getter]
    fn status(&self) -> Option<&str> {
        self.0.status.as_deref()
    }

    #[getter]
    fn tracker(&self) -> Option<&str> {
        self.0.tracker.as_deref()
    }

    #[getter]
    fn closed(&self) -> Option<PyTimestamp> {
        self.0.closed.map(PyTimestamp)
    }

    #[getter]
    fn created(&self) -> Option<PyTimestamp> {
        self.0.created.map(PyTimestamp)
    }

    #[getter]
    fn updated(&self) -> Option<PyTimestamp> {
        self.0.updated.map(PyTimestamp)
    }

    #[getter]
    fn comments(&self) -> Vec<Comment> {
        self.0.comments.iter().cloned().map(Into::into).collect()
    }
}

impl From<redmine::Issue> for Issue {
    fn from(value: redmine::Issue) -> Self {
        Self(value)
    }
}

#[pyclass(module = "bugbite.redmine", frozen, eq, str)]
#[derive(Debug, PartialEq, Eq, Display)]
pub(super) struct Comment(redmine::Comment);

#[pymethods]
impl Comment {
    #[getter]
    fn count(&self) -> u64 {
        self.0.count
    }

    #[getter]
    fn text(&self) -> &str {
        &self.0.text
    }

    #[getter]
    fn user(&self) -> String {
        self.0.user.to_string()
    }

    #[getter]
    fn created(&self) -> PyTimestamp {
        PyTimestamp(self.0.created)
    }
}

impl From<redmine::Comment> for Comment {
    fn from(value: redmine::Comment) -> Self {
        Self(value)
    }
}
