use std::fmt::Display;
use std::str::FromStr;

use bugbite::service::bugzilla::update;
use bugbite::traits::{Merge, RequestSend, RequestTemplate};
use indexmap::IndexMap;
use jiff::{Timestamp, tz::TimeZone};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyDateTime, PyDict, PyTzInfo};

use crate::args::{ItemId, OneOrMany, Strings, Variadic};
use crate::kwargs::Kwargs;

struct Params {
    alias: Option<OneOrMany<SetChange<String>>>,
    assignee: Option<String>,
    blocks: Option<OneOrMany<SetChange<u64>>>,
    cc: Option<OneOrMany<SetChange<String>>>,
    comment: Option<String>,
    comment_is_private: Option<bool>,
    component: Option<String>,
    depends: Option<OneOrMany<SetChange<u64>>>,
    duplicate_of: Option<u64>,
    groups: Option<OneOrMany<SetChange<String>>>,
    keywords: Option<OneOrMany<SetChange<String>>>,
    os: Option<String>,
    platform: Option<String>,
    priority: Option<String>,
    product: Option<String>,
    qa: Option<String>,
    resolution: Option<String>,
    see_also: Option<OneOrMany<SetChange<String>>>,
    severity: Option<String>,
    status: Option<String>,
    summary: Option<String>,
    target: Option<String>,
    url: Option<String>,
    version: Option<String>,
    whiteboard: Option<String>,
    custom_fields: Option<IndexMap<String, String>>,
}

impl<'py> TryFrom<Kwargs<'py>> for Params {
    type Error = PyErr;

    fn try_from(mut kw: Kwargs<'py>) -> PyResult<Self> {
        Ok(Self {
            alias: kw.take("alias")?,
            assignee: kw.take("assignee")?,
            blocks: kw.take("blocks")?,
            cc: kw.take("cc")?,
            comment: kw.take("comment")?,
            comment_is_private: kw.take("comment_is_private")?,
            component: kw.take("component")?,
            depends: kw.take("depends")?,
            duplicate_of: kw.take("duplicate_of")?,
            groups: kw.take("groups")?,
            keywords: kw.take("keywords")?,
            os: kw.take("os")?,
            platform: kw.take("platform")?,
            priority: kw.take("priority")?,
            product: kw.take("product")?,
            qa: kw.take("qa")?,
            resolution: kw.take("resolution")?,
            see_also: kw.take("see_also")?,
            severity: kw.take("severity")?,
            status: kw.take("status")?,
            summary: kw.take("summary")?,
            target: kw.take("target")?,
            url: kw.take("url")?,
            version: kw.take("version")?,
            whiteboard: kw.take("whiteboard")?,
            custom_fields: kw.into_string_map()?,
        })
    }
}

#[derive(Debug, Clone)]
struct SetChange<T>(update::SetChange<T>);

impl<T> From<SetChange<T>> for update::SetChange<T> {
    fn from(val: SetChange<T>) -> Self {
        val.0
    }
}

impl<'a, 'py, T> FromPyObject<'a, 'py> for SetChange<T>
where
    T: FromStr + FromPyObjectOwned<'py>,
    T::Err: Display,
{
    type Error = PyErr;

    fn extract(obj: Borrowed<'a, 'py, PyAny>) -> Result<Self, Self::Error> {
        // 1. If the Python value is a string, check for '+', '-', or '=' prefixes
        if let Ok(s) = obj.extract::<String>() {
            let change = if let Some(rest) = s.strip_prefix('+') {
                let val = rest
                    .parse::<T>()
                    .map_err(|e| PyValueError::new_err(e.to_string()))?;
                update::SetChange::Add(val)
            } else if let Some(rest) = s.strip_prefix('-') {
                let val = rest
                    .parse::<T>()
                    .map_err(|e| PyValueError::new_err(e.to_string()))?;
                update::SetChange::Remove(val)
            } else if let Some(rest) = s.strip_prefix('=') {
                let val = rest
                    .parse::<T>()
                    .map_err(|e| PyValueError::new_err(e.to_string()))?;
                update::SetChange::Set(val)
            } else {
                let val = s
                    .parse::<T>()
                    .map_err(|e| PyValueError::new_err(e.to_string()))?;
                update::SetChange::Set(val)
            };
            return Ok(SetChange(change));
        }

        // 2. Otherwise (e.g. a Python `int` passed for `SetChange<u64>`), extract `T` directly as `Set`
        let val = obj.extract::<T>().map_err(Into::into)?;
        Ok(SetChange(update::SetChange::Set(val)))
    }
}

impl Merge<Params> for update::Parameters {
    fn merge(&mut self, other: Params) {
        let params = Self {
            alias: other.alias.map(Into::into),
            assignee: other.assignee,
            blocks: other.blocks.map(Into::into),
            cc: other.cc.map(Into::into),
            comment: other.comment,
            comment_is_private: other.comment_is_private,
            component: other.component,
            depends: other.depends.map(Into::into),
            duplicate_of: other.duplicate_of,
            groups: other.groups.map(Into::into),
            keywords: other.keywords.map(Into::into),
            os: other.os,
            platform: other.platform,
            priority: other.priority,
            product: other.product,
            qa: other.qa,
            resolution: other.resolution,
            see_also: other.see_also.map(Into::into),
            severity: other.severity,
            status: other.status,
            summary: other.summary,
            target: other.target,
            url: other.url,
            version: other.version,
            whiteboard: other.whiteboard,
            custom_fields: other.custom_fields,

            // TODO: currently unhandled fields
            comment_from: None,
            comment_privacy: None,
            flags: None,
        };

        self.merge(params)
    }
}

/// Summary of changes applied to a single bug during an update request.
#[pyclass(module = "bugbite.bugzilla")]
#[derive(Debug, Clone)]
pub(crate) struct BugChange {
    /// The unique numeric ID of the updated bug.
    #[pyo3(get)]
    pub id: u64,

    /// Timestamp when the bug was updated (in UTC).
    updated: Timestamp,

    /// Text of the comment added during the update, if any.
    #[pyo3(get)]
    pub comment: Option<String>,

    /// Mapping of modified field names to their corresponding `FieldChange` details.
    #[pyo3(get)]
    pub changes: IndexMap<String, FieldChange>,
}

#[pymethods]
impl BugChange {
    // TODO: migrate to native PyO3 jiff support once a jiff-1 feature is added
    /// The exact time that this update was done at, for the bug (in UTC).
    ///
    /// If no changes occured then this is the last time the bug was updated.
    #[getter]
    fn updated<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDateTime>> {
        let dt = TimeZone::UTC.to_datetime(self.updated);
        let utc = PyTzInfo::utc(py)?;
        PyDateTime::new(
            py,
            dt.year() as i32,
            dt.month() as u8,
            dt.day() as u8,
            dt.hour() as u8,
            dt.minute() as u8,
            dt.second() as u8,
            (dt.subsec_nanosecond() / 1_000) as u32,
            Some(&utc),
        )
    }

    fn __bool__(&self) -> bool {
        self.comment.is_some() || !self.changes.is_empty()
    }
}

impl From<update::BugChange> for BugChange {
    fn from(value: update::BugChange) -> Self {
        Self {
            id: value.id,
            updated: value.updated,
            comment: value.comment,
            changes: value
                .changes
                .into_iter()
                .map(|(k, v)| (k, FieldChange(v)))
                .collect(),
        }
    }
}

/// Represents the before-and-after values for a single modified Bugzilla field.
#[pyclass(module = "bugbite.bugzilla", frozen, eq, hash)]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct FieldChange(update::FieldChange);

#[pymethods]
impl FieldChange {
    #[new]
    #[pyo3(signature = (added = vec![], removed = vec![]))]
    fn new(added: Vec<String>, removed: Vec<String>) -> Self {
        Self(update::FieldChange { added, removed })
    }

    /// The values added to the field.
    #[getter]
    fn added(&self) -> Vec<String> {
        self.0.added.clone()
    }

    /// The values removed from the field.
    #[getter]
    fn removed(&self) -> Vec<String> {
        self.0.removed.clone()
    }

    fn __str__(&self) -> String {
        self.0.to_string()
    }

    fn __repr__(&self) -> String {
        format!(
            "FieldChange(added={:?}, removed={:?})",
            self.0.added, self.0.removed
        )
    }
}

pub(crate) fn send(
    service: &update::Bugzilla,
    ids: Variadic<ItemId>,
    kwargs: Option<&Bound<'_, PyDict>>,
) -> PyResult<impl std::future::Future<Output = PyResult<Vec<BugChange>>> + Send + use<>> {
    let mut kwargs = Kwargs::try_from(kwargs)?;
    let template: Option<Strings> = kwargs.take("template")?;
    let params = Params::try_from(kwargs)?;

    let mut request = service.update(ids);

    // merge attributes from templates
    if let Some(values) = template {
        for value in values {
            request.load_template(&value)?;
        }
    }

    // function parameters override template
    request.params.merge(params);

    Ok(async move {
        let changes = request.send().await?;
        Ok(changes.into_iter().map(BugChange::from).collect::<Vec<_>>())
    })
}
