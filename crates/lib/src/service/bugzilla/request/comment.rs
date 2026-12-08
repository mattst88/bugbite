use crate::service::bugzilla::Bugzilla;

pub mod get;
pub mod get_item;
pub mod tag;

impl Bugzilla {
    /// Returns a handle for comment endpoints.
    ///
    /// See [`Client`] for available operations.
    pub fn comment(&self) -> Client<'_> {
        Client(self)
    }
}

#[derive(Clone, Copy)]
pub struct Client<'a>(&'a Bugzilla);

impl<'a> Client<'a> {
    /// Create a request to get the specified comments.
    pub fn get<I>(&self, ids: I) -> get::Request
    where
        I: IntoIterator<Item = u64>,
    {
        get::Request::new(self.0.clone(), ids)
    }

    /// Create a request to get comments from the specified bugs.
    pub fn get_item<I>(&self, ids: I) -> get_item::Request
    where
        I: IntoIterator,
        I::Item: std::fmt::Display,
    {
        get_item::Request::new(self.0.clone(), ids)
    }

    /// Create a request to tag the comments from the specified bugs.
    pub fn tag<I>(&self, ids: I) -> tag::Request
    where
        I: IntoIterator,
        I::Item: std::fmt::Display,
    {
        tag::Request::new(self.0.clone(), ids)
    }
}
