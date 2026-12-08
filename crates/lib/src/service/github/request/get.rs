use tracing::debug;

use crate::service::github::Github;
use crate::service::github::objects::Issue;
use crate::traits::RequestSend;

// public request creation API
impl Github {
    pub fn get<I>(&self, _ids: I) -> Request
    where
        I: IntoIterator<Item = u64>,
    {
        todo!("get requests unsupported")
    }
}

#[derive(Debug)]
pub struct Request(Vec<reqwest::Request>);

impl RequestSend for Request {
    type Output = Vec<Issue>;

    async fn send(&self) -> crate::Result<Self::Output> {
        debug!("{:?}", self.0);
        todo!()
    }
}
