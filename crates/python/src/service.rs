use bugbite::traits::WebClient;
use pyo3::prelude::*;

pub(crate) mod bugzilla;
pub(crate) mod redmine;

#[pyclass(eq, eq_int)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ServiceKind {
    Bugzilla,
    Github,
    Redmine,
}

impl From<bugbite::service::ServiceKind> for ServiceKind {
    fn from(kind: bugbite::service::ServiceKind) -> Self {
        match kind {
            bugbite::service::ServiceKind::Bugzilla => ServiceKind::Bugzilla,
            bugbite::service::ServiceKind::Github => todo!(),
            bugbite::service::ServiceKind::Redmine => ServiceKind::Redmine,
        }
    }
}

impl From<ServiceKind> for bugbite::service::ServiceKind {
    fn from(kind: ServiceKind) -> Self {
        match kind {
            ServiceKind::Bugzilla => bugbite::service::ServiceKind::Bugzilla,
            ServiceKind::Github => todo!(),
            ServiceKind::Redmine => bugbite::service::ServiceKind::Redmine,
        }
    }
}

#[derive(IntoPyObject)]
pub(crate) enum Service {
    Bugzilla(bugzilla::Bugzilla),
    Redmine(redmine::Redmine),
}

impl TryFrom<Config> for Service {
    type Error = PyErr;

    fn try_from(config: Config) -> Result<Self, Self::Error> {
        let base = config.base();
        let name = config.name();

        match config.kind() {
            ServiceKind::Bugzilla => {
                bugzilla::Bugzilla::from_env(base, Some(name)).map(Self::Bugzilla)
            }
            ServiceKind::Github => todo!(),
            ServiceKind::Redmine => redmine::Redmine::from_env(base, Some(name)).map(Self::Redmine),
        }
    }
}

#[pyclass(module = "bugbite.service")]
pub(super) struct Config(bugbite::service::Config);

impl From<bugbite::service::Config> for Config {
    fn from(value: bugbite::service::Config) -> Self {
        Self(value)
    }
}

#[pymethods]
impl Config {
    #[getter]
    fn base(&self) -> &str {
        self.0.base().as_str()
    }

    #[getter]
    fn kind(&self) -> ServiceKind {
        self.0.kind().into()
    }

    #[getter]
    fn name(&self) -> &str {
        self.0.name()
    }
}
