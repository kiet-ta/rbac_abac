# AuthZ Engine Monorepo

[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Go](https://img.shields.io/badge/Go-1.22%2B-00ADD8.svg)](https://go.dev/)
[![Rust](https://img.shields.io/badge/Rust-1.75%2B-000000.svg)](https://www.rust-lang.org/)
[![gRPC](https://img.shields.io/badge/API-gRPC-244c5a.svg)](https://grpc.io/)

High-performance authorization engine with:
- **Go Control Plane** for policy/tenant/role management.
- **Rust Data Plane** for low-latency permission evaluation.
- **Shared protobuf contract** for strict interoperability.

---

## Table of contents
- [Why this project exists](#why-this-project-exists)
- [Architecture](#architecture)
- [Core features](#core-features)
- [Repository layout](#repository-layout)
- [Prerequisites](#prerequisites)
- [Quick start (local)](#quick-start-local)
- [Configuration](#configuration)
- [API surface](#api-surface)
- [How caching works](#how-caching-works)
- [Documentation](#documentation)
- [Development commands](#development-commands)
- [Roadmap](#roadmap)

## Why this project exists
Most systems need both:
1. **Flexible policy management** (CRUD, schema evolution, observability), and
2. **Fast runtime authorization checks** (minimal latency per request).

AuthZ Engine separates these concerns into two planes to optimize both paths.

## Architecture

```mermaid
flowchart LR
	 Client[Client / API Gateway] -->|CheckPermission gRPC| DP[Rust Data Plane]
	 Admin[Admin/API Caller] -->|REST| CP[Go Control Plane]
	 DP -->|Cache miss gRPC| CP
	 CP --> PG[(PostgreSQL)]
	 CP -->|Publish invalidation| Redis[(Redis Pub/Sub + L2 Cache)]
	 DP --> Redis
	 DP --> L1[(Moka L1 Cache)]
```

### Components
- **Control Plane (Go):**
  - REST endpoints for tenants, roles, and policies.
  - Internal gRPC endpoint `ControlPlaneInternalService.GetPolicies`.
  - Persists to PostgreSQL and publishes cache invalidation events to Redis.
- **Data Plane (Rust):**
  - gRPC endpoints: `CheckPermission`, `TranslateAST`.
  - L1 in-memory cache (Moka) + L2 distributed cache (Redis).
  - Fallback to Control Plane on cache miss.
  - In-memory AST evaluator and SQL translation with safe bindings.
- **Contracts (Proto):**
  - Single source of truth for AST structure and inter-service APIs.

## Core features
- Multi-tenant authorization model.
- RBAC primitives (roles, role permissions).
- ABAC policy engine with AST-based conditions.
- Dynamic AST-to-SQL translation with field whitelist.
- Dual-layer caching with Redis-based invalidation.
- Structured logging and request correlation support.

## Repository layout
```text
contracts/      # protobuf contract (authz_ast.proto)
control-plane/  # Go service: REST admin + internal gRPC
data-plane/     # Rust service: runtime authorization engine
docs/           # detailed architecture and source-code analysis
```

## Prerequisites
- Go 1.22+
- Rust 1.75+
- Docker + Docker Compose
- Protobuf compiler (`protoc`) if regenerating contracts

## Quick start (local)

1. Start infrastructure:
	- PostgreSQL
	- Redis

2. Configure environment:
	- Copy `.env.example` to `.env`
	- Adjust values if needed

3. Start Control Plane:
	- from `control-plane/`: run service (or use Makefile)

4. Start Data Plane:
	- from `data-plane/`: run `cargo run`

5. Send gRPC permission checks to Data Plane on `DATA_PLANE_GRPC_PORT` (default `50052`).

## Configuration
Environment variables (see `.env.example`):
- `APP_ENV`
- `DATABASE_URL`
- `REDIS_URL`
- `CONTROL_PLANE_HTTP_PORT`
- `CONTROL_PLANE_GRPC_PORT`
- `CONTROL_PLANE_GRPC_HOST` (default `localhost`)
- `DATA_PLANE_GRPC_PORT`
- `DATA_PLANE_METRICS_PORT` (default `9090`)
- `CONTROL_PLANE_FALLBACK_TIMEOUT_MS` (default `2000`)
- `CONTROL_PLANE_FALLBACK_RETRIES` (default `2`, allowed `0..5`)
- `CONTROL_PLANE_FALLBACK_BACKOFF_MS` (default `100`, allowed `10..2000`)
- `ADMIN_API_KEY` (required in production for admin REST APIs)
- `OTEL_EXPORTER_OTLP_ENDPOINT` (optional OTLP collector endpoint, e.g. `http://otel-collector:4317`)
- `OTEL_SERVICE_NAME` (optional service name for traces, default `authz-data-plane`)
- `OTEL_TRACES_SAMPLER_RATIO` (optional ratio in `[0.0..1.0]`, default `1.0`)
- `OTEL_EXPORT_TIMEOUT_MS` (optional OTLP export timeout in ms, allowed `100..30000`, default `5000`)

Production startup safeguards:
- Data-plane enforces `APP_ENV` allowlist (`development`, `test`, `staging`, `production`).
- Data-plane validates `CONTROL_PLANE_FALLBACK_TIMEOUT_MS` range (`100..10000`).
- Data-plane validates fallback retry and backoff bounds to avoid runaway retry storms.
- Data-plane requires different values for gRPC and metrics ports.
- Data-plane verifies Redis connectivity during startup.
- In production, `CONTROL_PLANE_GRPC_HOST` cannot be `localhost`.
- In production, `REDIS_URL` cannot target localhost/127.0.0.1.
- In production, `REDIS_URL` must use `rediss://`.
- If `OTEL_EXPORTER_OTLP_ENDPOINT` is configured, data-plane enables OTLP tracing export.
- In production, OTLP endpoint must use `https://`.
- OTLP export timeout is bounded to avoid stalled exporter calls impacting runtime stability.
- Control-plane performs startup config validation for required DB/Redis/port settings.
- Data-plane uses a centralized typed config loader with validation and regression tests.

## API surface

### Control Plane REST (`/api/v1`)
- Protected by API key header `X-Admin-API-Key` when `ADMIN_API_KEY` is configured.
- `POST /tenants`
- `GET /tenants/{tenantID}`
- `POST /roles`
- `POST /roles/{roleID}/permissions`
- `POST /policies`
- `GET /policies/{policyID}`
- `DELETE /policies/{policyID}`

### API response UX conventions
- Error responses are returned as structured JSON:
	- `error.code`
	- `error.message`
	- `error.request_id`
- This improves consistency, troubleshooting speed, and operator experience.

### Control Plane Observability
- `GET /metrics` (Prometheus-style counters for admin auth middleware)
- `GET /health` (liveness probe)
- `GET /ready` (readiness probe with Postgres/Redis dependency checks)

### Data Plane gRPC
- `DataPlaneService.CheckPermission`
- `DataPlaneService.TranslateAST`

### Data Plane Observability
- `GET /` on `DATA_PLANE_METRICS_PORT` (endpoint discovery)
- `GET /metrics` on `DATA_PLANE_METRICS_PORT` (Prometheus-style runtime counters)
- `GET /health` on `DATA_PLANE_METRICS_PORT` (liveness probe)
- `GET /ready` on `DATA_PLANE_METRICS_PORT` (readiness probe)
- Optional OTLP trace export when `OTEL_EXPORTER_OTLP_ENDPOINT` is set

Probe UX conventions:
- `health`/`ready` now return structured JSON with `service`, `status`, and `uptime_seconds`.

### Data Plane request guardrails
- `CheckPermission` and `TranslateAst` enforce bounded input validation:
	- max `policy_id` length
	- max `tenant_id` length
	- max context item count
	- max context key/value sizes
- Invalid requests are rejected early and tracked via `authz_data_plane_invalid_requests_total`.
- AST depth is bounded to protect against pathological nested expressions.

### Cross-service tracing and fallback telemetry
- Data-plane now propagates incoming `x-request-id` metadata when calling control-plane fallback gRPC.
- Data-plane forwards W3C trace context metadata (`traceparent`, `tracestate`) and `baggage` with size guards.
- Data-plane only forwards `traceparent` when it passes W3C format validation.
- Data-plane validates `tracestate`/`baggage` member format before forwarding.
- Fallback client errors returned to callers are sanitized to avoid leaking internal transport details.
- Fallback latency is exported via:
	- `authz_data_plane_cache_fallback_latency_ms_total`
	- `authz_data_plane_cache_fallback_latency_samples_total`
	- `authz_data_plane_cache_fallback_latency_ms_avg`
- Fallback retry attempts are exported via `authz_data_plane_cache_fallback_retry_total`.

### Control Plane internal gRPC
- `ControlPlaneInternalService.GetPolicies`

## How caching works
1. Data Plane checks L1 (Moka).
2. On miss, checks L2 (Redis).
3. On miss, fetches from Control Plane gRPC.
4. Policy changes in Control Plane publish invalidation events.
5. Data Plane subscriber evicts stale entries in both L1 and L2.

## Documentation
Detailed technical documents are in [docs/README.md](docs/README.md):
- Architecture walkthrough
- Flowcharts and sequence diagrams
- Security/performance review
- File-by-file source map
- Concepts and syntax glossary

## Development commands

### Control Plane (`control-plane/Makefile`)
- `make run`
- `make build`
- `make test`
- `make lint`
- `make migrate-up`
- `make migrate-down`
- `make proto`

### Data Plane
- Build: `cargo build`
- Run: `cargo run`
- Test: `cargo test`

## Roadmap
- Add strong request validation (policy AST schema checks).
- Add authentication/rate-limiting for admin APIs.
- Add TLS/mTLS for internal gRPC in production.
- Add metrics dashboard (cache hit ratio, fallback rate, invalidation lag).
