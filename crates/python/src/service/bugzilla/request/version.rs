use bugbite::traits::RequestSend;
use bugbite_python_macros::sync_methods;
use pyo3::prelude::*;
use pyo3_async_runtimes::tokio::future_into_py;

use crate::service::bugzilla::{Bugzilla, BugzillaSync};

#[sync_methods(BugzillaSync)]
#[pymethods]
impl Bugzilla {
    /// Retrieve the Bugzilla server version.
    ///
    /// Returns:
    ///     str: Bugzilla server version string.
    fn version<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let request = self.0.version();
        future_into_py(py, async move { Ok(request.send().await?) })
    }
}
