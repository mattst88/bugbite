use crate::service::bugzilla::Bugzilla;

pub mod create;
pub mod get;
pub mod get_item;
pub mod search;
pub mod update;

impl Bugzilla {
    /// Returns a handle for attachment endpoints.
    ///
    /// See [`Client`] for available operations.
    pub fn attachment(&self) -> Client<'_> {
        Client(self)
    }
}

#[derive(Clone, Copy)]
pub struct Client<'a>(&'a Bugzilla);

impl<'a> Client<'a> {
    /// Create a request to add attachments to the specified bugs.
    pub fn create<I>(&self, ids: I) -> create::Request
    where
        I: IntoIterator,
        I::Item: std::fmt::Display,
    {
        create::Request::new(self.0.clone(), ids)
    }

    /// Create a request to get the specified attachments.
    pub fn get<I>(&self, ids: I) -> get::Request
    where
        I: IntoIterator<Item = u64>,
    {
        get::Request::new(self.0.clone(), ids)
    }

    /// Create a request to get attachments from the specified bugs.
    pub fn get_item<I>(&self, ids: I) -> get_item::Request
    where
        I: IntoIterator,
        I::Item: std::fmt::Display,
    {
        get_item::Request::new(self.0.clone(), ids)
    }

    /// Create a request to search for attachments.
    pub fn search(&self) -> search::Request {
        search::Request::new(self.0.clone())
    }

    /// Create a request to update the specified attachments.
    pub fn update<I>(&self, ids: I) -> update::Request
    where
        I: IntoIterator<Item = u64>,
    {
        update::Request::new(self.0.clone(), ids)
    }
}
