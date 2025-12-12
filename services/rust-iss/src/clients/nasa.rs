use serde_json::Value;
use crate::clients::http::HttpClient;
use crate::domain::errors::Error;

pub struct NasaClient {
    client: HttpClient,
    base_url: String,
    api_key: String,
}

impl NasaClient {
    pub fn new(client: HttpClient, base_url: String, api_key: String) -> Self {
        NasaClient { client, base_url, api_key }
    }

    pub async fn fetch_apod(&self) -> Result<Value, Error> {
        let url = format!("{}planetary/apod?thumbs=true", self.base_url);
        let url = if self.api_key.is_empty() {
            url
        } else {
            format!("{}&api_key={}", url, self.api_key)
        };
        self.client.get(&url).await
    }

    pub async fn fetch_neo_feed(&self, start: &str, end: &str) -> Result<Value, Error> {
        let url = format!("{}neo/rest/v1/feed?start_date={}&end_date={}", 
            self.base_url, start, end);
        let url = if self.api_key.is_empty() {
            url
        } else {
            format!("{}&api_key={}", url, self.api_key)
        };
        self.client.get(&url).await
    }

    pub async fn fetch_flr(&self, start: &str, end: &str) -> Result<Value, Error> {
        let url = format!("{}DONKI/FLR?startDate={}&endDate={}", 
            self.base_url, start, end);
        let url = if self.api_key.is_empty() {
            url
        } else {
            format!("{}&api_key={}", url, self.api_key)
        };
        self.client.get(&url).await
    }

    pub async fn fetch_cme(&self, start: &str, end: &str) -> Result<Value, Error> {
        let url = format!("{}DONKI/CME?startDate={}&endDate={}", 
            self.base_url, start, end);
        let url = if self.api_key.is_empty() {
            url
        } else {
            format!("{}&api_key={}", url, self.api_key)
        };
        self.client.get(&url).await
    }
}
