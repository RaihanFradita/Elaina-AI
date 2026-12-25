from fastapi import FastAPI

app = FastAPI(
    title="Elaina-AI Service",
    description="Placeholder terkontrol untuk Tahap 3-5.",
    version="0.1.0",
)


@app.get("/health")
async def health_check() -> dict[str, str]:
    """Endpoint health check minimal untuk AI Service."""
    return {
        "status": "ok",
        "service": "elaina-ai-service",
    }
