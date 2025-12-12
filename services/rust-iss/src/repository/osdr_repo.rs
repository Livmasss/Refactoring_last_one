use chrono::{DateTime, Utc};
use sqlx::PgPool;
use serde_json::Value;
use crate::domain::{OsdrItem, Error};

#[derive(Clone)]
pub struct OsdrRepository {
    pool: PgPool,
}

impl OsdrRepository {
    pub fn new(pool: PgPool) -> Self {
        OsdrRepository { pool }
    }

    pub async fn upsert(&self, item: &OsdrItem) -> Result<(), Error> {
        sqlx::query(
            "INSERT INTO osdr_items(dataset_id, title, status, updated_at, raw)
             VALUES($1, $2, $3, $4, $5)
             ON CONFLICT(dataset_id) DO UPDATE SET
               title=EXCLUDED.title,
               status=EXCLUDED.status,
               updated_at=EXCLUDED.updated_at,
               raw=EXCLUDED.raw
             WHERE EXCLUDED.updated_at > osdr_items.updated_at"
        )
        .bind(&item.dataset_id)
        .bind(&item.title)
        .bind(&item.status)
        .bind(&item.updated_at)
        .bind(&item.raw)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn list(&self, limit: i64, offset: i64) -> Result<Vec<OsdrItem>, Error> {
        let rows = sqlx::query_as::<_, (i64, Option<String>, Option<String>, Option<String>, Option<DateTime<Utc>>, DateTime<Utc>, Value)>(
            "SELECT id, dataset_id, title, status, updated_at, inserted_at, raw
             FROM osdr_items
             ORDER BY inserted_at DESC
             LIMIT $1 OFFSET $2"
        )
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(|(id, dataset_id, title, status, updated_at, inserted_at, raw)| {
            OsdrItem { id, dataset_id, title, status, updated_at, inserted_at, raw }
        }).collect())
    }

    pub async fn count(&self) -> Result<i64, Error> {
        let row = sqlx::query_as::<_, (i64,)>("SELECT COUNT(*) FROM osdr_items")
            .fetch_one(&self.pool)
            .await?;

        Ok(row.0)
    }
}
