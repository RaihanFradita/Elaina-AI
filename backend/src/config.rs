use std::env;

#[derive(Clone, Debug)]
pub struct Config {
    pub host: String,
    pub port: u16,
    pub database_url: String,
    pub ollama_base_url: String,
    pub ollama_model: String,
    pub ai_service_url: String,
}

impl Config {
    /// Memuat konfigurasi dari environment variables (dengan fallback default yang aman untuk lokal).
    pub fn from_env() -> Result<Self, String> {
        let host = env::var("BACKEND_HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
        let port = env::var("BACKEND_PORT")
            .unwrap_or_else(|_| "8080".to_string())
            .parse::<u16>()
            .map_err(|e| format!("BACKEND_PORT tidak valid: {e}"))?;

        let database_url = env::var("DATABASE_URL")
            .unwrap_or_else(|_| "postgres://postgres:postgres@localhost:5432/elaina_ai".to_string());

        let ollama_base_url =
            env::var("OLLAMA_BASE_URL").unwrap_or_else(|_| "http://127.0.0.1:11434".to_string());
        let ollama_model =
            env::var("OLLAMA_MODEL").unwrap_or_else(|_| "qwen3:4b".to_string());

        let ai_service_url =
            env::var("AI_SERVICE_URL").unwrap_or_else(|_| "http://127.0.0.1:8001".to_string());

        Ok(Self {
            host,
            port,
            database_url,
            ollama_base_url,
            ollama_model,
            ai_service_url,
        })
    }
}
