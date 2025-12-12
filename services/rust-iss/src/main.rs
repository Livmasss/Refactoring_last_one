use rust_iss::{
    config::Config,
    db::init_db,
    routes::create_router,
    tracing_setup::setup_tracing,
    middleware::state::AppState,
};
use sqlx::postgres::PgPoolOptions;
use tracing::info;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    setup_tracing();
    let config = Config::from_env()?;
    
    let pool = PgPoolOptions::new()
        .max_connections(config.db_pool_size)
        .connect(&config.database_url)
        .await?;
    
    init_db(&pool).await?;
    info!("Database initialized");
    
    let state = AppState::new(pool, config).await?;
    let app = create_router(state.clone());
    
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", 3000)).await?;
    info!("rust_iss listening on 0.0.0.0:3000");
    
    axum::serve(listener, app.into_make_service_with_connect_info::<std::net::SocketAddr>())
        .await?;
    
    Ok(())
}
