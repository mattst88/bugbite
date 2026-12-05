use jiff::Timestamp;
use pyo3::prelude::*;
use pyo3::types::{PyDateTime, PyTzInfo};

/// Wrapper to convert `jiff::Timestamp` into a Python UTC `datetime`.
pub(crate) struct PyTimestamp(pub(crate) Timestamp);

impl<'py> IntoPyObject<'py> for PyTimestamp {
    type Target = PyDateTime;
    type Output = Bound<'py, Self::Target>;
    type Error = PyErr;

    fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
        let secs = self.0.as_second() as f64;
        let micros = self.0.subsec_microsecond() as f64 / 1_000_000.0;
        let tz = PyTzInfo::utc(py)?;
        PyDateTime::from_timestamp(py, secs + micros, Some(&tz))
    }
}
