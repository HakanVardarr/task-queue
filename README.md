# Task Queue

A production-ready distributed task queue built with Rust, Redis Streams, and PostgreSQL.

## Architecture

```
┌─────────────┐     XADD      ┌───────────────┐     XREADGROUP    ┌─────────────────┐
│  axum API   │ ────────────► │ Redis Streams │ ────────────────► │  Worker Pool    │
│  :3000      │               │  jobs stream  │                   │  4 tokio tasks  │
└─────────────┘               └───────────────┘                   └────────┬────────┘
       │                                                                    │
       │ INSERT                                                    UPDATE   │
       ▼                                                                    ▼
┌─────────────┐                                                   ┌─────────────────┐
│  PostgreSQL │ ◄─────────────────────────────────────────────────│   PostgreSQL    │
│  jobs table │                                                   │  status update  │
└─────────────┘                                                   └─────────────────┘
                                                                            │
                                                              ┌─────────────┴──────────────┐
                                                              │                            │
                                                         ✅ Success                   ❌ Failure
                                                              │                            │
                                                           XACK                    Exponential
                                                              │                    Backoff + Retry
                                                         completed                         │
                                                                                 retry >= max
                                                                                           │
                                                                                    Dead Letter
                                                                                      Queue
```

## Features

- **3 job types** — `SendEmail`, `WebhookDispatch`, `GenerateReport`
- **Reliable delivery** — at-least-once with Redis Streams consumer groups
- **Retry + DLQ** — exponential backoff, dead letter queue after max retries
- **Observability** — Prometheus metrics + Grafana dashboards
- **PostgreSQL** — full job history with status tracking
- **Docker** — fully containerized, single `docker compose up`

## Tech Stack

| Layer | Technology |
|-------|-----------|
| Language | Rust |
| Async runtime | tokio |
| HTTP API | axum |
| Message broker | Redis Streams |
| Database | PostgreSQL + sqlx |
| Email | lettre + Mailtrap |
| HTTP client | reqwest |
| Metrics | Prometheus + Grafana |
| Containerization | Docker + Docker Compose |
| Load testing | k6 |

## Project Structure

```
task-queue/
├── crates/
│   ├── core/        # Shared types: Job, JobPayload, RedisClient, Database
│   ├── api/         # HTTP API (axum) — POST /jobs, GET /jobs/:id
│   └── worker/      # Worker pool — Redis consumer, job processor, retry logic
├── migrations/      # PostgreSQL migrations
├── k6/              # Load test scripts
├── docs/            # Benchmark results
├── docker-compose.yml
├── Dockerfile.api
├── Dockerfile.worker
└── prometheus.yml
```

## Getting Started

### Prerequisites

- Docker + Docker Compose
- Rust 1.85+
- sqlx-cli (`cargo install sqlx-cli --no-default-features --features postgres`)

### Run with Docker

```bash
# Clone the repo
git clone https://github.com/senin/task-queue
cd task-queue

# Copy env file and fill in credentials
cp .env.example .env

# Start everything
docker compose up -d
```

Services:
- API: `http://localhost:3000`
- Prometheus: `http://localhost:9090`
- Grafana: `http://localhost:3001` (admin/admin)

### Run locally

```bash
# Start infrastructure
docker compose up -d redis postgres

# Run migrations
export DATABASE_URL="postgresql://taskqueue:taskqueue@localhost:5432/taskqueue"
sqlx migrate run

# Start worker
RUST_LOG=info WORKER_COUNT=4 cargo run -p worker

# Start API
RUST_LOG=info cargo run -p api
```

## API

### Create a job

```bash
POST /jobs
Content-Type: application/json
```

**SendEmail**
```json
{
  "payload": {
    "type": "send_email",
    "from": null,
    "to": "user@example.com",
    "subject": "Hello",
    "body": "World"
  }
}
```

**WebhookDispatch**
```json
{
  "payload": {
    "type": "webhook_dispatch",
    "url": "https://example.com/webhook",
    "payload": { "event": "user.created" },
    "secret": "my-secret"
  }
}
```

**GenerateReport**
```json
{
  "payload": {
    "type": "generate_report",
    "user_id": "user-123",
    "date_range": "2026-05-26",
    "format": "csv"
  }
}
```

**Response**
```json
{
  "id": "550e8400-e29b-41d4-a716-446655440000",
  "status": "pending"
}
```

### Get job status

```bash
GET /jobs/:id
```

```json
{
  "id": "550e8400-e29b-41d4-a716-446655440000",
  "status": "completed",
  "payload": { ... },
  "retry_count": 0,
  "max_retries": 3,
  "last_error": null,
  "created_at": "2026-05-26T11:04:47Z",
  "updated_at": "2026-05-26T11:04:54Z"
}
```

### Job statuses

| Status | Description |
|--------|-------------|
| `pending` | Queued in Redis, waiting for a worker |
| `running` | Being processed by a worker |
| `completed` | Successfully processed |
| `failed` | Failed, will be retried |
| `dead` | Max retries exceeded, moved to DLQ |

## Retry Logic

Failed jobs are retried with exponential backoff:

| Attempt | Wait |
|---------|------|
| 1st retry | 2s |
| 2nd retry | 4s |
| 3rd retry | 8s |
| After 3 failures | Moved to `jobs_dlq` stream |

## Metrics

Worker and API expose Prometheus metrics:

| Metric | Type | Description |
|--------|------|-------------|
| `jobs_total` | Counter | Total jobs created, by type |
| `job_duration_seconds` | Histogram | Processing duration, by type and status |
| `jobs_failed_total` | Counter | Failed jobs, by type |

## Benchmark

See [docs/benchmark.md](docs/benchmark.md) for full results.

| | Smoke Test | Stress Test |
|--|-----------|-------------|
| VUs | 10 | 100 |
| Duration | 30s | 2m30s |
| Request rate | 93 req/s | **360 req/s** |
| p95 latency | 9.96ms | **11.84ms** |
| Error rate | 0% | **0%** |

> Note: Stress test uses `webhook_dispatch` jobs only. `send_email` jobs may fail under high load due to Mailtrap free tier rate limits — this is an external service constraint, not a system issue.

## Environment Variables

| Variable | Default | Description |
|----------|---------|-------------|
| `REDIS_URL` | `redis://127.0.0.1:6379` | Redis connection URL |
| `DATABASE_URL` | — | PostgreSQL connection URL |
| `WORKER_COUNT` | `4` | Number of concurrent workers |
| `SMTP_HOST` | — | SMTP server host |
| `SMTP_PORT` | — | SMTP server port |
| `SMTP_USERNAME` | — | SMTP username |
| `SMTP_PASSWORD` | — | SMTP password |
| `SMTP_FROM` | `noreply@taskqueue.dev` | Default sender address |