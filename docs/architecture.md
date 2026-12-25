# Keputusan Arsitektur (Locked)

Dokumen ini mencatat keputusan arsitektur inti untuk **Elaina-AI** yang sudah dikunci agar pengembangan tetap konsisten.

## 1. Primary Backend: Rust + Axum + SQLx

- **Framework Web**: `axum` dipilih karena performa tinggi, type-safety, dan integrasi alami dengan ekosistem `tokio`.
- **Database & ORM/Query**: `sqlx` dengan PostgreSQL (`PgPool`) untuk query SQL terverifikasi dan migrasi terstruktur di `backend/migrations/`.
- **Error Handling**: Terpusat melalui `AppError` di `backend/src/errors.rs` agar seluruh endpoint menghasilkan format JSON error yang konsisten.
- **Shared State**: `AppState` di `backend/src/state.rs` memegang koneksi pool database (`PgPool`), HTTP client (`reqwest::Client`), dan konfigurasi (`Config`).

## 2. LLM Lokal: Ollama (Qwen3-4B)

- Inferensi awal berjalan secara lokal melalui **Ollama** dengan model default `qwen3:4b`.
- Backend Rust berkomunikasi langsung dengan API Ollama melalui `backend/src/services/ollama.rs`.

## 3. AI Service: Python + FastAPI (Placeholder Tahap 3–5)

- `ai-service/` disiapkan sebagai layanan terpisah untuk kebutuhan khusus Python pada Tahap 3–5 (seperti pipeline embedding, RAG, atau pemrosesan dokumen lanjutan).
- Pada tahap awal, `ai-service/` hanya menyediakan endpoint `GET /health` sebagai kerangka kesiapan integrasi.

## 4. Skema Database Awal

- `conversations`: Menyimpan sesi percakapan (`id`, `title`, `created_at`, `updated_at`).
- `messages`: Menyimpan riwayat pesan per percakapan (`id`, `conversation_id`, `role`, `content`, `created_at`).
