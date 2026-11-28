use std::sync::OnceLock;

use jiff::Timestamp;
use pyo3::prelude::*;
use pyo3::types::{PyDateTime, PyTzInfo};

/// Convert rust-based Timestamp into PyDateTime.
pub(crate) fn datetime(value: Timestamp, py: Python<'_>) -> PyResult<Bound<'_, PyDateTime>> {
    let timestamp = value.as_second() as f64;
    let tz = PyTzInfo::utc(py)?;
    PyDateTime::from_timestamp(py, timestamp, Some(&tz))
}

/// Return a static tokio runtime.
pub(crate) fn tokio() -> &'static tokio::runtime::Runtime {
    static RT: OnceLock<tokio::runtime::Runtime> = OnceLock::new();
    RT.get_or_init(|| tokio::runtime::Runtime::new().unwrap())
}
