use tracing_subscriber::{fmt, prelude::*, EnvFilter};

pub fn setup_tracing() {
    let env_filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info"));

    tracing_subscriber::registry()
        .with(
            fmt::layer()
                .with_writer(std::io::stdout)
                .with_target(true)
                .with_level(true)
        )
        .with(env_filter)
        .init();
}
