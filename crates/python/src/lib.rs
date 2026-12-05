use bugbite::error::python::BugbiteError;
use pyo3::prelude::*;

mod args;
mod config;
mod kwargs;
mod macros;
mod service;
mod traits;
mod utils;

/// Python library for bugbite.
#[pymodule]
#[pyo3(name = "bugbite")]
mod ext {
    use super::*;

    #[pymodule_export]
    use BugbiteError;

    #[pymodule]
    mod bugzilla {
        use crate::service::bugzilla;

        #[pymodule_export]
        use bugzilla::{Bug, Bugzilla, BugzillaSync, Change, Comment, Event};

        #[pymodule_export]
        use bugzilla::requests::update::{BugChange, FieldChange};
    }

    #[pymodule]
    mod config {
        #[pymodule_export]
        use crate::config::Config;
    }

    #[pymodule]
    mod redmine {
        #[pymodule_export]
        use crate::service::redmine::{Issue, Redmine, RedmineSync};
    }

    #[pymodule]
    mod service {
        #[pymodule_export]
        use crate::service::Config;
    }

    #[pymodule_init]
    fn init(m: &Bound<'_, PyModule>) -> PyResult<()> {
        let sys_modules = m.py().import("sys")?.getattr("modules")?;
        for name in ["bugzilla", "config", "service", "redmine"] {
            sys_modules.set_item(format!("bugbite.{name}"), m.getattr(name)?)?;
        }
        Ok(())
    }
}
