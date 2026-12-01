use std::io;

use crate::Router;

const DEFAULT_HTTP_ADDRESS: &str = "0.0.0.0:3000";

/// The application entry point: configure it, add routes, then `run` it.
pub struct App {
    http_address: String,
    router: Router,
    config_error: Option<io::Error>,
}

impl App {
    pub fn new() -> Self {
        Self {
            http_address: DEFAULT_HTTP_ADDRESS.to_owned(),
            router: Router::default(),
            config_error: None,
        }
    }

    /// Loads a `.env` file if there is one, then reads settings from the environment.
    ///
    /// Settings that are not set keep their defaults:
    /// - `HTTP_ADDRESS`: `0.0.0.0:3000`
    ///
    /// A malformed `.env` file is reported when [`App::run`] is called.
    pub fn configure(mut self) -> Self {
        if let Err(err) = dotenvy::dotenv()
            && !err.not_found()
        {
            self.config_error = Some(io::Error::other(format!("failed to load .env: {err}")));
        }

        if let Ok(address) = std::env::var("HTTP_ADDRESS") {
            self.http_address = address;
        }

        self
    }

    /// Adds routes. Can be called more than once; routes accumulate.
    pub fn with_router(mut self, f: impl FnOnce(&mut Router)) -> Self {
        f(&mut self.router);
        self
    }

    /// Binds to the configured address and serves requests until the process stops.
    ///
    /// Also starts logging to the terminal at level `info`, unless a logger is already set.
    /// Set `RUST_LOG` (for example `RUST_LOG=debug`) to change the level.
    pub async fn run(self) -> io::Result<()> {
        init_logging();

        if let Some(err) = self.config_error {
            return Err(err);
        }

        let listener = tokio::net::TcpListener::bind(&self.http_address).await?;
        tracing::info!("Running HTTP server on http://{}", listener.local_addr()?);
        axum::serve(listener, self.router.into_inner()).await
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

/// Logs to the terminal at `info` by default, or at the level `RUST_LOG` sets.
/// Does nothing if the application already set up its own logger.
fn init_logging() {
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));
    let _ = tracing_subscriber::fmt().with_env_filter(filter).try_init();
}
