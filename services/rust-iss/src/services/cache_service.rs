use crate::clients::{NasaClient, SpaceXClient};
use crate::domain::{Error, CacheEntry};
use crate::repository::CacheRepository;
use chrono::{Duration, Utc};
use tracing::info;

pub struct CacheService {
    nasa_client: NasaClient,
    spacex_client: SpaceXClient,
    repo: CacheRepository,
}

impl CacheService {
    pub fn new(
        nasa_client: NasaClient,
        spacex_client: SpaceXClient,
        repo: CacheRepository,
    ) -> Self {
        CacheService {
            nasa_client,
            spacex_client,
            repo,
        }
    }

    pub async fn refresh_apod(&self) -> Result<CacheEntry, Error> {
        info!("Refreshing APOD cache");
        let payload = self.nasa_client.fetch_apod().await?;
        let _id = self.repo.store("apod", &payload).await?;
        self.repo
            .latest("apod")
            .await?
            .ok_or_else(|| Error::NotFound("APOD cache not found".to_string()))
    }

    pub async fn refresh_neo(&self) -> Result<CacheEntry, Error> {
        info!("Refreshing NeoWs cache");
        let today = Utc::now().date_naive();
        let start = today - Duration::days(2);
        let payload = self.nasa_client.fetch_neo_feed(&start.to_string(), &today.to_string()).await?;
        let _id = self.repo.store("neo", &payload).await?;
        self.repo
            .latest("neo")
            .await?
            .ok_or_else(|| Error::NotFound("Neo cache not found".to_string()))
    }

    pub async fn refresh_flr(&self) -> Result<CacheEntry, Error> {
        info!("Refreshing FLR cache");
        let today = Utc::now().date_naive();
        let start = today - Duration::days(5);
        let payload = self.nasa_client.fetch_flr(&start.to_string(), &today.to_string()).await?;
        let _id = self.repo.store("flr", &payload).await?;
        self.repo
            .latest("flr")
            .await?
            .ok_or_else(|| Error::NotFound("FLR cache not found".to_string()))
    }

    pub async fn refresh_cme(&self) -> Result<CacheEntry, Error> {
        info!("Refreshing CME cache");
        let today = Utc::now().date_naive();
        let start = today - Duration::days(5);
        let payload = self.nasa_client.fetch_cme(&start.to_string(), &today.to_string()).await?;
        let _id = self.repo.store("cme", &payload).await?;
        self.repo
            .latest("cme")
            .await?
            .ok_or_else(|| Error::NotFound("CME cache not found".to_string()))
    }

    pub async fn refresh_spacex(&self) -> Result<CacheEntry, Error> {
        info!("Refreshing SpaceX cache");
        let payload = self.spacex_client.fetch_next_launch().await?;
        let _id = self.repo.store("spacex", &payload).await?;
        self.repo
            .latest("spacex")
            .await?
            .ok_or_else(|| Error::NotFound("SpaceX cache not found".to_string()))
    }

    pub async fn get_latest(&self, source: &str) -> Result<Option<CacheEntry>, Error> {
        validate_source(source)?;
        self.repo.latest(source).await
    }

    pub async fn get_summary(&self) -> Result<serde_json::Value, Error> {
        let sources = vec!["apod", "neo", "flr", "cme", "spacex"];
        let entries = self.repo.latest_all(&sources).await?;
        
        let mut summary = serde_json::json!({});
        for entry in entries {
            summary[&entry.source] = serde_json::json!({
                "at": entry.fetched_at,
                "payload": entry.payload
            });
        }
        
        Ok(summary)
    }
}

fn validate_source(src: &str) -> Result<(), Error> {
    const ALLOWED: &[&str] = &["apod", "neo", "flr", "cme", "spacex"];
    if ALLOWED.contains(&src) {
        Ok(())
    } else {
        Err(Error::InvalidSource(src.to_string()))
    }
}
