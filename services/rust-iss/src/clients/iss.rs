use serde_json::Value;
use crate::clients::http::HttpClient;
use crate::domain::errors::Error;

pub struct IssClient {
    client: HttpClient,
    url: String,
}

impl IssClient {
    pub fn new(client: HttpClient, url: String) -> Self {
        IssClient { client, url }
    }

    pub async fn fetch_position(&self) -> Result<Value, Error> {
        self.client.get(&self.url).await
    }
}
