use axum::{extract::State, Json};
use serde::Serialize;

use crate::{errors::AppError, services::ollama, state::AppState};

#[derive(Serialize)]
pub struct HealthResponse {
    pub status: String,
    pub service: String,
    pub ollama_model: String,
    pub ollama_reachable: bool,
}

/// Endpoint GET /health untuk memeriksa status server dan konektivitas awal Ollama.
pub async fn health_check(State(state): State<AppState>) -> Result<Json<HealthResponse>, AppError> {
    let ollama_reachable = ollama::check_connection(&state.http, &state.config.ollama_base_url)
        .await
        .unwrap_or(false);

    Ok(Json(HealthResponse {
        status: "ok".to_string(),
        service: "elaina-backend".to_string(),
        ollama_model: state.config.ollama_model.clone(),
        ollama_reachable,
    }))
}
