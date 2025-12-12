use crate::clients::NasaClient;
use crate::domain::{Error, OsdrItem};
use crate::repository::OsdrRepository;
use serde_json::Value;
use tracing::info;

pub struct OsdrService {
    client: NasaClient,
    repo: OsdrRepository,
}

impl OsdrService {
    pub fn new(client: NasaClient, repo: OsdrRepository) -> Self {
        OsdrService { client, repo }
    }

    pub async fn sync_datasets(&self) -> Result<usize, Error> {
        info!("Syncing OSDR datasets");
        
        let json = self.client.fetch_osdr().await?;
        let items = extract_array(&json);

        let mut written = 0usize;
        for item in items {
            let dataset_id = extract_string(&item, &["dataset_id", "id", "uuid", "studyId"]);
            let title = extract_string(&item, &["title", "name", "label"]);
            let status = extract_string(&item, &["status", "state", "lifecycle"]);
            let updated = extract_datetime(&item, &["updated", "updated_at", "modified"]);

            let osdr_item = OsdrItem {
                id: 0,
                dataset_id,
                title,
                status,
                updated_at: updated,
                inserted_at: chrono::Utc::now(),
                raw: item,
            };

            self.repo.upsert(&osdr_item).await?;
            written += 1;
        }

        Ok(written)
    }

    pub async fn list(&self, limit: i64, offset: i64) -> Result<Vec<OsdrItem>, Error> {
        self.repo.list(limit, offset).await
    }

    pub async fn count(&self) -> Result<i64, Error> {
        self.repo.count().await
    }
}

fn extract_array(v: &Value) -> Vec<Value> {
    if let Some(a) = v.as_array() {
        a.clone()
    } else if let Some(v) = v.get("items").and_then(|x| x.as_array()) {
        v.clone()
    } else if let Some(v) = v.get("results").and_then(|x| x.as_array()) {
        v.clone()
    } else {
        vec![v.clone()]
    }
}

fn extract_string(v: &Value, keys: &[&str]) -> Option<String> {
    for k in keys {
        if let Some(x) = v.get(k) {
            if let Some(s) = x.as_str() {
                if !s.is_empty() {
                    return Some(s.to_string());
                }
            } else if x.is_number() {
                return Some(x.to_string());
            }
        }
    }
    None
}

fn extract_datetime(v: &Value, keys: &[&str]) -> Option<chrono::DateTime<chrono::Utc>> {
    use chrono::{DateTime, NaiveDateTime, TimeZone, Utc};
    
    for k in keys {
        if let Some(x) = v.get(k) {
            if let Some(s) = x.as_str() {
                if let Ok(dt) = s.parse::<DateTime<Utc>>() {
                    return Some(dt);
                }
                if let Ok(ndt) = NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S") {
                    return Some(Utc.from_utc_datetime(&ndt));
                }
            } else if let Some(n) = x.as_i64() {
                return Some(Utc.timestamp_opt(n, 0).single().unwrap_or_else(Utc::now));
            }
        }
    }
    None
}
