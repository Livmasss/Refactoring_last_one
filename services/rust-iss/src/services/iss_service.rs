use crate::clients::IssClient;
use crate::domain::{Error, IssRecord, IssTrend};
use crate::repository::IssRepository;
use chrono::Utc;
use serde_json::Value;
use tracing::info;

pub struct IssService {
    client: IssClient,
    repo: IssRepository,
}

impl IssService {
    pub fn new(client: IssClient, repo: IssRepository) -> Self {
        IssService { client, repo }
    }

    pub async fn sync_latest(&self) -> Result<IssRecord, Error> {
        info!("Syncing latest ISS data");
        
        let payload = self.client.fetch_position().await?;
        let _id = self.repo.store("https://api.wheretheiss.at/v1/satellites/25544", &payload).await?;
        
        self.repo
            .latest()
            .await?
            .ok_or_else(|| Error::NotFound("ISS record not found".to_string()))
    }

    pub async fn get_latest(&self) -> Result<Option<IssRecord>, Error> {
        self.repo.latest().await
    }

    pub async fn compute_trend(&self) -> Result<IssTrend, Error> {
        let records = self.repo.last_n(2).await?;

        if records.len() < 2 {
            return Ok(IssTrend {
                movement: false,
                delta_km: 0.0,
                dt_sec: 0.0,
                velocity_kmh: None,
                from_time: None,
                to_time: None,
                from_lat: None,
                from_lon: None,
                to_lat: None,
                to_lon: None,
            });
        }

        let t2 = records.fetched_at;
        let t1 = records.fetched_at;
        let p2 = &records.payload;
        let p1 = &records.payload;

        let lat1 = extract_f64(p1, "latitude");
        let lon1 = extract_f64(p1, "longitude");
        let lat2 = extract_f64(p2, "latitude");
        let lon2 = extract_f64(p2, "longitude");
        let v2 = extract_f64(p2, "velocity");

        let mut delta_km = 0.0;
        let mut movement = false;
        if let (Some(a1), Some(o1), Some(a2), Some(o2)) = (lat1, lon1, lat2, lon2) {
            delta_km = haversine_km(a1, o1, a2, o2);
            movement = delta_km > 0.1;
        }
        let dt_sec = (t2 - t1).num_milliseconds() as f64 / 1000.0;

        Ok(IssTrend {
            movement,
            delta_km,
            dt_sec,
            velocity_kmh: v2,
            from_time: Some(t1),
            to_time: Some(t2),
            from_lat: lat1,
            from_lon: lon1,
            to_lat: lat2,
            to_lon: lon2,
        })
    }
}

fn extract_f64(v: &Value, key: &str) -> Option<f64> {
    v.get(key)
        .and_then(|x| {
            if let Some(f) = x.as_f64() {
                Some(f)
            } else if let Some(s) = x.as_str() {
                s.parse().ok()
            } else {
                None
            }
        })
}

fn haversine_km(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    let rlat1 = lat1.to_radians();
    let rlat2 = lat2.to_radians();
    let dlat = (lat2 - lat1).to_radians();
    let dlon = (lon2 - lon1).to_radians();
    let a = (dlat / 2.0).sin().powi(2)
        + rlat1.cos() * rlat2.cos() * (dlon / 2.0).sin().powi(2);
    let c = 2.0 * a.sqrt().atan2((1.0 - a).sqrt());
    6371.0 * c
}
