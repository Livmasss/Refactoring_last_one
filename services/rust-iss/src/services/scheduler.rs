use crate::domain::Error;
use crate::services::Services;
use sqlx::PgPool;
use std::sync::Arc;
use std::time::Duration;
use tracing::{error, info};

pub struct TaskScheduler {
    pool: Arc<PgPool>,
    services: Arc<Services>,
    intervals: TaskIntervals,
}

pub struct TaskIntervals {
    pub iss: Duration,
    pub osdr: Duration,
    pub apod: Duration,
    pub neo: Duration,
    pub cme: Duration,
    pub flr: Duration,
    pub spacex: Duration,
}

impl TaskScheduler {
    pub fn new(
        pool: Arc<PgPool>,
        services: Arc<Services>,
        intervals: TaskIntervals,
    ) -> Self {
        TaskScheduler {
            pool,
            services,
            intervals,
        }
    }

    pub fn spawn_all(self) {
        self.spawn_task("iss", self.intervals.iss, 1001);
        self.spawn_task("osdr", self.intervals.osdr, 1002);
        self.spawn_task("apod", self.intervals.apod, 1003);
        self.spawn_task("neo", self.intervals.neo, 1004);
        self.spawn_task("flr", self.intervals.flr, 1005);
        self.spawn_task("cme", self.intervals.cme, 1006);
        self.spawn_task("spacex", self.intervals.spacex, 1007);
    }

    fn spawn_task(&self, name: &str, interval: Duration, lock_id: i64) {
        let pool = self.pool.clone();
        let services = self.services.clone();
        let task_name = name.to_string();

        tokio::spawn(async move {
            loop {
                match acquire_advisory_lock(&pool, lock_id).await {
                    Ok(true) => {
                        match execute_task(&task_name, &services).await {
                            Ok(_) => info!("Task {} completed successfully", task_name),
                            Err(e) => error!("Task {} failed: {}", task_name, e),
                        }
                        let _ = release_advisory_lock(&pool, lock_id).await;
                    }
                    Ok(false) => {
                        // Another instance is running this task
                    }
                    Err(e) => {
                        error!("Failed to acquire lock for {}: {}", task_name, e);
                    }
                }

                tokio::time::sleep(interval).await;
            }
        });
    }
}

async fn execute_task(name: &str, services: &Services) -> Result<(), Error> {
    match name {
        "iss" => {
            let _ = services.iss.sync_latest().await;
        }
        "osdr" => {
            let _ = services.osdr.sync_datasets().await;
        }
        "apod" => {
            let _ = services.cache.refresh_apod().await;
        }
        "neo" => {
            let _ = services.cache.refresh_neo().await;
        }
        "flr" => {
            let _ = services.cache.refresh_flr().await;
        }
        "cme" => {
            let _ = services.cache.refresh_cme().await;
        }
        "spacex" => {
            let _ = services.cache.refresh_spacex().await;
        }
        _ => {}
    }
    Ok(())
}

async fn acquire_advisory_lock(pool: &PgPool, lock_id: i64) -> Result<bool, Error> {
    let result: (bool,) = sqlx::query_as("SELECT pg_try_advisory_lock($1)")
        .bind(lock_id)
        .fetch_one(pool)
        .await
        .map_err(|e| Error::Lock(e.to_string()))?;

    Ok(result.0)
}

async fn release_advisory_lock(pool: &PgPool, lock_id: i64) -> Result<bool, Error> {
    let result: (bool,) = sqlx::query_as("SELECT pg_advisory_unlock($1)")
        .bind(lock_id)
        .fetch_one(pool)
        .await
        .map_err(|e| Error::Lock(e.to_string()))?;

    Ok(result.0)
}
