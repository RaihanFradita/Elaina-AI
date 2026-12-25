# AGENTS.md — Kontrak Aturan Arsitektur Elaina-AI

> Salinan dari `GEMINI.md` untuk kompatibilitas dengan AI CLI lain.

Dokumen ini adalah kontrak aturan arsitektur utama untuk AI CLI saat bekerja di repositori `elaina-ai`.

## 1. Prinsip Arsitektur Utama

- **Primary Backend (`backend/`)**: Menggunakan **Rust + Axum + SQLx (PostgreSQL)**. Semua endpoint utama, manajemen state percakapan, autentikasi (jika ada), orkestrasi request, dan integrasi awal ke Ollama ditangani di sini.
- **LLM Inference Lokal**: Menggunakan **Ollama** dengan model default `qwen3:4b`. Komunikasi awal dilakukan langsung dari `backend/` via HTTP (`services/ollama.rs`).
- **AI Service (`ai-service/`)**: Menggunakan **Python + FastAPI**. Saat ini berstatus **placeholder terkontrol** untuk Tahap 3–5 (misalnya RAG, embedding, atau pipeline ML khusus Python). Jangan memindahkan logika backend utama ke Python.
- **Database**: PostgreSQL dengan migrasi SQLx yang terkelola di `backend/migrations/`.

## 2. Aturan Pengembangan

1. **Pemisahan Tanggung Jawab**:
   - `routes/` hanya menangani HTTP request/response dan validasi input.
   - `services/` menangani logika integrasi eksternal (seperti Ollama) dan business logic.
   - `errors.rs` menjadi satu-satunya sumber format error response yang seragam (`AppError`).
   - `state.rs` menyimpan `AppState` bersama (`PgPool`, `reqwest::Client`, `Config`).
2. **Keamanan & Konfigurasi**:
   - Jangan pernah melakukan commit file `.env` atau secret asli ke repositori.
   - Semua konfigurasi baru harus didaftarkan di `.env.example` dan dimuat melalui `backend/src/config.rs`.
3. **Migrasi Database**:
   - Setiap perubahan skema database wajib dibuat sebagai file migrasi baru bernomor urut di `backend/migrations/`.
4. **Konsistensi Dokumen**:
   - `AGENTS.md` harus selalu sinkron dengan `GEMINI.md`.
   - Keputusan arsitektur penting harus dicatat di `docs/architecture.md`.
