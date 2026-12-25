use reqwest::Client;
use serde::{Deserialize, Serialize};

use crate::errors::AppError;

#[derive(Serialize)]
struct OllamaGenerateRequest<'a> {
    model: &'a str,
    prompt: &'a str,
    stream: bool,
}

#[derive(Deserialize)]
pub struct OllamaGenerateResponse {
    pub response: String,
    pub done: bool,
}

/// Memeriksa apakah server Ollama lokal dapat dijangkau melalui `/api/tags`.
pub async fn check_connection(http: &Client, base_url: &str) -> Result<bool, AppError> {
    let url = format!("{}/api/tags", base_url.trim_end_matches('/'));
    let resp = http
        .get(&url)
        .send()
        .await
        .map_err(|e| AppError::ExternalService(format!("Gagal menghubungi Ollama: {e}")))?;

    Ok(resp.status().is_success())
}

/// Mengirim prompt sederhana ke Ollama (default model: qwen3:4b) tanpa streaming.
pub async fn generate(
    http: &Client,
    base_url: &str,
    model: &str,
    prompt: &str,
) -> Result<OllamaGenerateResponse, AppError> {
    let url = format!("{}/api/generate", base_url.trim_end_matches('/'));
    let payload = OllamaGenerateRequest {
        model,
        prompt,
        stream: false,
    };

    let resp = http
        .post(&url)
        .json(&payload)
        .send()
        .await
        .map_err(|e| AppError::ExternalService(format!("Request ke Ollama gagal: {e}")))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        return Err(AppError::ExternalService(format!(
            "Ollama mengembalikan status {status}: {text}"
        )));
    }

    resp.json::<OllamaGenerateResponse>()
        .await
        .map_err(|e| AppError::ExternalService(format!("Gagal parse respons Ollama: {e}")))
}
