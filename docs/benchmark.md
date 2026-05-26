# Benchmark Results

## Environment

| | |
|--|--|
| OS | macOS (Apple Silicon) |
| API | axum (Rust) |
| Worker | 4 concurrent tokio tasks |
| Queue | Redis Streams |
| Database | PostgreSQL 16 |
| Tool | k6 |

---

## Smoke Test — 10 VUs, 30s

```bash
k6 run k6/smoke.js
```

| Metric | Value |
|--------|-------|
| Total requests | 2,801 |
| Request rate | 93.13 req/s |
| Success rate | 100% |
| Avg latency | 6.47ms |
| p90 latency | 9.15ms |
| p95 latency | 9.96ms |
| Max latency | 48.83ms |
| Failed requests | 0 |
| Data received | 482 KB |
| Data sent | 687 KB |

### Checks

| Check | Result |
|-------|--------|
| status is 200 | ✅ 2801 / 2801 |
| has job id | ✅ 2801 / 2801 |

---

## Stress Test — ramp up to 100 VUs, 2m30s

```bash
k6 run k6/stress.js
```

### Stages

| Stage | Duration | Target VUs |
|-------|----------|------------|
| Ramp up | 30s | 10 |
| Load | 1m | 50 |
| Peak | 30s | 100 |
| Ramp down | 30s | 0 |

### Results

| Metric | Value |
|--------|-------|
| Total requests | 53,993 |
| Request rate | 359.91 req/s |
| Success rate | 100% |
| Avg latency | 4.76ms |
| Median latency | 3.52ms |
| p90 latency | 10.23ms |
| p95 latency | 11.84ms |
| Max latency | 91.99ms |
| Failed requests | 0 |
| Data received | 9.3 MB |
| Data sent | 13 MB |

### Thresholds

| Threshold | Target | Result |
|-----------|--------|--------|
| p95 latency | < 500ms | ✅ 11.84ms |
| Error rate | < 1% | ✅ 0.00% |

### Checks

| Check | Result |
|-------|--------|
| status is 200 | ✅ 53993 / 53993 |

---

## Summary

| | Smoke Test | Stress Test |
|--|-----------|-------------|
| VUs | 10 | 100 |
| Duration | 30s | 2m30s |
| Total requests | 2,801 | 53,993 |
| Request rate | 93 req/s | 360 req/s |
| p95 latency | 9.96ms | 11.84ms |
| Error rate | 0% | 0% |

At peak load (100 concurrent users), the system handled **360 requests/second** with a p95 latency of **11.84ms** and **zero errors**.
Latency remained stable even as VUs increased from 10 to 100 — p95 grew by only ~2ms.

---

## Notes

- Latency measures job creation only (Redis publish + PostgreSQL insert)
- Worker processing is asynchronous — jobs are queued and processed independently
- External webhook calls (httpbin.org) happen in the worker, not measured here
- Results may vary based on hardware and network conditions