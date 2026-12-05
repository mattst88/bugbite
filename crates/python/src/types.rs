use pyo3::prelude::*;
use pyo3::types::{PyDateTime, PyFrozenSet, PyTzInfo};

/// Wrapper to convert `jiff::Timestamp` into a Python UTC `datetime`.
pub(crate) struct Timestamp(pub(crate) jiff::Timestamp);

impl<'py> IntoPyObject<'py> for Timestamp {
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

/// Wrapper to convert any Rust iterable into a Python `frozenset`.
pub(crate) struct FrozenSet<I>(pub(crate) I);

impl<'py, I> IntoPyObject<'py> for FrozenSet<I>
where
    I: IntoIterator,
    I::Item: IntoPyObject<'py>,
{
    type Target = PyFrozenSet;
    type Output = Bound<'py, Self::Target>;
    type Error = PyErr;

    fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
        PyFrozenSet::new(py, self.0)
    }
}
