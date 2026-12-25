# Elaina-AI

Sistem asisten AI lokal dengan arsitektur modular yang berpusat pada backend Rust (Axum + SQLx) dan integrasi model lokal Ollama (`qwen3:4b`), serta placeholder terkontrol layanan AI berbasis Python (FastAPI) untuk tahap lanjutan.

## Struktur Proyek

```text
elaina-ai/
├── GEMINI.md                  # Kontrak aturan arsitektur utama untuk AI CLI
├── AGENTS.md                  # Salinan dari GEMINI.md untuk kompatibilitas CLI lain
├── .env.example               # Template variabel environment (tanpa secret asli)
├── .gitignore
├── README.md
├── backend/                   # Primary Backend (Rust + Axum + SQLx)
├── ai-service/                # Placeholder terkontrol untuk Tahap 3–5 (Python)
└── docs/
    └── architecture.md        # Keputusan arsitektur yang sudah dikunci
```

## Menjalankan Secara Lokal

### 1. Siapkan Environment

Salin `.env.example` menjadi `.env` dan sesuaikan nilainya (terutama `DATABASE_URL`).

### 2. Primary Backend (`backend/`)

```bash
cd backend
cargo run
```

Endpoint health check: `GET http://127.0.0.1:8080/health`

### 3. AI Service (`ai-service/`)

```bash
cd ai-service
pip install -r requirements.txt
uvicorn app.main:app --host 127.0.0.1 --port 8001 --reload
```

Endpoint health check: `GET http://127.0.0.1:8001/health`
