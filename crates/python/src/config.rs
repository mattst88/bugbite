use pyo3::exceptions::{PyKeyError, PyValueError};
use pyo3::prelude::*;

use crate::service;

#[pyclass(mapping, module = "bugbite.config")]
pub(super) struct Config(bugbite::config::Config);

#[pymethods]
impl Config {
    #[new]
    fn new() -> PyResult<Self> {
        let config = bugbite::config::Config::new()?;
        Ok(Self(config))
    }

    /// Get a service instance using a configured connection name.
    fn service(&self, name: &str) -> PyResult<service::Service> {
        let Some(config) = self.0.services.get(name) else {
            return Err(PyValueError::new_err(format!("unknown connection: {name}")));
        };

        let config: service::Config = config.clone().into();
        config.try_into()
    }

    fn __iter__(&self) -> PyResult<_Iter> {
        Ok(_Iter(self.0.services.clone().into_iter()))
    }

    fn __len__(&self) -> usize {
        self.0.services.len()
    }

    fn __contains__(&self, object: &Bound<'_, PyAny>) -> bool {
        object
            .extract::<&str>()
            .is_ok_and(|name| self.0.services.contains_key(name))
    }

    fn __getitem__(&self, object: &Bound<'_, PyAny>) -> PyResult<service::Config> {
        if let Ok(name) = object.extract::<&str>()
            && let Some(service) = self.0.services.get(name)
        {
            Ok(service.clone().into())
        } else {
            Err(PyKeyError::new_err(object.clone().unbind()))
        }
    }
}

#[pyclass]
struct _Iter(indexmap::map::IntoIter<String, bugbite::service::Config>);

#[pymethods]
impl _Iter {
    fn __iter__(slf: PyRef<'_, Self>) -> PyRef<'_, Self> {
        slf
    }

    fn __next__(mut slf: PyRefMut<'_, Self>) -> Option<(String, service::Config)> {
        slf.0.next().map(|(name, config)| (name, config.into()))
    }
}
