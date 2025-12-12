use chrono::{DateTime, Utc};
use sqlx::PgPool;
use serde_json::Value;
use crate::domain::{CacheEntry, Error};

#[derive(Clone)]
pub struct CacheRepository {
    pool: PgPool,
}

impl CacheRepository {
    pub fn new(pool: PgPool) -> Self {
        CacheRepository { pool }
    }

    pub async fn store(&self, source: &str, payload: &Value) -> Result<i64, Error> {
        let row = sqlx::query_as::<_, (i64,)>(
            "INSERT INTO space_cache(source, payload, fetched_at)
             VALUES($1, $2, now())
             RETURNING id"
        )
        .bind(source)
        .bind(payload)
        .fetch_one(&self.pool)
        .await?;

        Ok(row.0)
    }

    pub async fn latest(&self, source: &str) -> Result<Option<CacheEntry>, Error> {
        let row = sqlx::query_as::<_, (i64, String, DateTime<Utc>, Value)>(
            "SELECT id, source, fetched_at, payload
             FROM space_cache
             WHERE source = $1
             ORDER BY fetched_at DESC
             LIMIT 1"
        )
        .bind(source)
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(|(id, source, fetched_at, payload)| {
            CacheEntry { id, source, fetched_at, payload }
        }))
    }

    pub async fn latest_all(&self, sources: &[&str]) -> Result<Vec<CacheEntry>, Error> {
        let rows = sqlx::query_as::<_, (i64, String, DateTime<Utc>, Value)>(
            "SELECT DISTINCT ON (source) id, source, fetched_at, payload
             FROM space_cache
             WHERE source = ANY($1)
             ORDER BY source, fetched_at DESC"
        )
        .bind(sources)
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(|(id, source, fetched_at, payload)| {
            CacheEntry { id, source, fetched_at, payload }
        }).collect())
    }
}
