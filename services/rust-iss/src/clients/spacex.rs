use serde_json::Value;
use crate::clients::http::HttpClient;
use crate::domain::errors::Error;

pub struct SpaceXClient {
    client: HttpClient,
    url: String,
}

impl SpaceXClient {
    pub fn new(client: HttpClient, url: String) -> Self {
        SpaceXClient { client, url }
    }

    pub async fn fetch_next_launch(&self) -> Result<Value, Error> {
        self.client.get(&self.url).await
    }
}
