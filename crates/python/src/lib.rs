use bugbite::error::python::BugbiteError;
use pyo3::prelude::*;

mod args;
mod bugzilla;
mod config;
mod kwargs;
mod macros;
mod redmine;
mod service;
mod traits;
mod utils;

/// Python library for bugbite.
#[pymodule]
#[pyo3(name = "_bugbite")]
mod ext {
    use super::*;

    #[pymodule_export]
    use BugbiteError;

    #[pymodule]
    mod bugzilla {
        #[pymodule_export]
        use crate::bugzilla::{Bug, Bugzilla, Change, Comment, Event};
    }

    #[pymodule]
    mod config {
        #[pymodule_export]
        use crate::config::Config;
    }

    #[pymodule]
    mod redmine {
        #[pymodule_export]
        use crate::redmine::{Issue, Redmine};
    }

    #[pymodule]
    mod service {
        #[pymodule_export]
        use crate::service::Config;
    }

    #[pymodule_init]
    fn init(m: &Bound<'_, PyModule>) -> PyResult<()> {
        let sys_modules = m.py().import("sys")?.getattr("modules")?;
        for name in ["bugzilla", "config", "redmine", "service"] {
            sys_modules.set_item(format!("bugbite._bugbite.{name}"), m.getattr(name)?)?;
        }
        Ok(())
    }
}
