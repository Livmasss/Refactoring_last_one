use std::sync::Arc;
use sqlx::PgPool;

use crate::config::Config;
use crate::clients::{HttpClient, IssClient, NasaClient, SpaceXClient};
use crate::repository::{Repositories, IssRepository, OsdrRepository, CacheRepository};
use crate::services::{Services, IssService, OsdrService, CacheService, TaskScheduler, TaskIntervals};
use crate::domain::{Error, models::*};
use crate::middleware::response::{ApiResponse, SuccessResponse};
use uuid::Uuid;

#[derive(Clone)]
pub struct AppState {
    pub pool: Arc<PgPool>,
    pub config: Arc<Config>,
    pub http_client: Arc<HttpClient>,
    pub repositories: Arc<Repositories>,
    pub services: Arc<Services>,
    pub trace_id: String,
}

impl AppState {
    pub async fn new(pool: PgPool, config: Config) -> Result<Self, Error> {
        let pool = Arc::new(pool);
        let config = Arc::new(config);

        // Create HTTP client
        let http_client = HttpClient::new(
            config.http_timeout(),
            config.http_connect_timeout(),
            config.retry_count,
            config.retry_backoff_ms,
            config.user_agent.clone(),
        )?;
        let http_client = Arc::new(http_client);

        // Create API clients
        let iss_client = IssClient::new(
            (*http_client).clone(),
            config.where_iss_url.clone(),
        );

        let nasa_client = NasaClient::new(
            (*http_client).clone(),
            config.nasa_api_url.clone(),
            config.nasa_api_key.clone(),
        );

        let spacex_client = SpaceXClient::new(
            (*http_client).clone(),
            "https://api.spacexdata.com/v4/launches/next".to_string(),
        );

        // Create repositories
        let iss_repo = IssRepository::new((*pool).clone());
        let osdr_repo = OsdrRepository::new((*pool).clone());
        let cache_repo = CacheRepository::new((*pool).clone());

        let repositories = Arc::new(Repositories::new(
            iss_repo.clone(),
            osdr_repo.clone(),
            cache_repo.clone(),
        ));

        // Create services
        let iss_service = IssService::new(iss_client, iss_repo);
        let osdr_service = OsdrService::new(nasa_client.clone(), osdr_repo);
        let cache_service = CacheService::new(nasa_client, spacex_client, cache_repo);

        let services = Arc::new(Services::new(
            iss_service,
            osdr_service,
            cache_service,
        ));

        // Spawn background tasks
        let task_intervals = TaskIntervals {
            iss: config.iss_interval(),
            osdr: config.osdr_interval(),
            apod: config.apod_interval(),
            neo: config.neo_interval(),
            cme: config.donki_interval(),
            flr: config.donki_interval(),
            spacex: config.spacex_interval(),
        };

        let scheduler = TaskScheduler::new(pool.clone(), services.clone(), task_intervals);
        scheduler.spawn_all();

        Ok(AppState {
            pool,
            config,
            http_client,
            repositories,
            services,
            trace_id: Uuid::new_v4().to_string(),
        })
    }

    pub fn with_trace_id(&self, trace_id: String) -> Self {
        AppState {
            pool: self.pool.clone(),
            config: self.config.clone(),
            http_client: self.http_client.clone(),
            repositories: self.repositories.clone(),
            services: self.services.clone(),
            trace_id,
        }
    }

    pub fn success_response<T: serde::Serialize>(&self, response: SuccessResponse<T>) -> ApiResponse<T> {
        response.into_api_response(self.trace_id.clone())
    }

    pub fn error_response<T: serde::Serialize>(&self, code: String, message: String) -> ApiResponse<T> {
        ApiResponse::error(code, message, self.trace_id.clone())
    }
}
