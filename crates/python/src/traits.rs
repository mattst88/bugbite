use pyo3::prelude::*;
use pyo3::types::PyString;

pub(crate) trait ToStr {
    fn to_str(&self) -> PyResult<&str>;
    fn to_str_owned(&self) -> PyResult<String> {
        self.to_str().map(|x| x.to_string())
    }
}

impl ToStr for Bound<'_, PyAny> {
    fn to_str(&self) -> PyResult<&str> {
        self.cast::<PyString>().map(|x| x.to_str())?
    }
}
