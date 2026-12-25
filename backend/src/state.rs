use reqwest::Client;
use sqlx::PgPool;

use crate::config::Config;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub http: Client,
    pub config: Config,
}

impl AppState {
    pub fn new(db: PgPool, http: Client, config: Config) -> Self {
        Self { db, http, config }
    }
}
