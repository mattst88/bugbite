use crate::service::bugzilla::Bugzilla;

pub mod create;
pub mod get;
pub mod update;

impl Bugzilla {
    /// Returns a handle for user endpoints.
    ///
    /// See [`Client`] for available operations.
    pub fn user(&self) -> Client<'_> {
        Client(self)
    }
}

#[derive(Clone, Copy)]
pub struct Client<'a>(&'a Bugzilla);

impl<'a> Client<'a> {
    /// Create a request to create the specified users.
    pub fn create<I>(&self, emails: I) -> create::Request
    where
        I: IntoIterator,
        I::Item: std::fmt::Display,
    {
        create::Request::new(self.0.clone(), emails)
    }

    /// Create a request to get the specified users.
    pub fn get<I>(&self, ids: I) -> get::Request
    where
        I: IntoIterator,
        I::Item: std::fmt::Display,
    {
        get::Request::new(self.0.clone(), ids)
    }

    /// Create a request to update the specified users.
    pub fn update<I>(&self, ids: I) -> update::Request
    where
        I: IntoIterator,
        I::Item: std::fmt::Display,
    {
        update::Request::new(self.0.clone(), ids)
    }
}
