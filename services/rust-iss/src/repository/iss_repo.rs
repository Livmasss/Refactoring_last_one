use chrono::{DateTime, Utc};
use sqlx::PgPool;
use serde_json::Value;
use crate::domain::{IssRecord, Error};

#[derive(Clone)]
pub struct IssRepository {
    pool: PgPool,
}

impl IssRepository {
    pub fn new(pool: PgPool) -> Self {
        IssRepository { pool }
    }

    pub async fn store(&self, source_url: &str, payload: &Value) -> Result<i64, Error> {
        let row = sqlx::query_as::<_, (i64,)>(
            "INSERT INTO iss_fetch_log(source_url, payload, fetched_at) 
             VALUES($1, $2, now()) 
             RETURNING id"
        )
        .bind(source_url)
        .bind(payload)
        .fetch_one(&self.pool)
        .await?;

        Ok(row.0)
    }

    pub async fn latest(&self) -> Result<Option<IssRecord>, Error> {
        let row = sqlx::query_as::<_, (i64, DateTime<Utc>, String, Value)>(
            "SELECT id, fetched_at, source_url, payload 
             FROM iss_fetch_log 
             ORDER BY id DESC LIMIT 1"
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(|(id, fetched_at, source_url, payload)| IssRecord {
            id,
            fetched_at,
            source_url,
            payload,
        }))
    }

    pub async fn last_n(&self, n: i64) -> Result<Vec<IssRecord>, Error> {
        let rows = sqlx::query_as::<_, (i64, DateTime<Utc>, String, Value)>(
            "SELECT id, fetched_at, source_url, payload 
             FROM iss_fetch_log 
             ORDER BY id DESC LIMIT $1"
        )
        .bind(n)
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(|(id, fetched_at, source_url, payload)| {
            IssRecord { id, fetched_at, source_url, payload }
        }).collect())
    }
}
