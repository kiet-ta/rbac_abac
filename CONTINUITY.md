Goal (incl. success criteria):
- Incrementally harden and improve AuthZ Engine on branch `improve`.
- Success criteria per cycle: touched components compile/test successfully, docs and agent state updated, and changes align with project rules.

Constraints/Assumptions:
- Go toolchain is unavailable in current environment (`go: command not found`).
- Rust toolchain is available and validated.
- Must follow `.agent/rules/project_rules.md` and AI_Docs workflows.

Key decisions:
- Start with high-impact, low-risk security and reliability fixes in Control Plane handlers and Data Plane runtime.
- Replace brittle SQL translator API usage with deterministic placeholder-based SQL generation plus strict field/operator validation.
- Add explicit invalidation error handling (remove silent failures).

State:
- In progress (iterative cycle on branch `improve`).

Done:
- Created and switched to branch `improve`.
- Added `.agent/AGENTS.md` execution playbook.
- Fixed Rust Data Plane compile blockers and validated `cargo test` passes.
- Hardened Go REST handlers with strict JSON decode, request size limits, and content-type checks.
- Removed silent Redis invalidation publish failures in Go ABAC service.
- Added control-plane HTTP hardening middleware: request throttling, request timeout, and defensive security headers.
- Added configurable admin API key authentication middleware for `/api/v1` routes.
- Added production startup guard requiring `ADMIN_API_KEY` when `APP_ENV=production`.
- Added translator unit tests covering SQL generation and unknown-field rejection.
- Updated environment and README documentation for admin API key behavior.
- Added control-plane `/metrics` endpoint with Prometheus-style admin auth counters.
- Added data-plane in-process metrics counters (request/cache/invalidation) with periodic structured snapshot logs.
- Added structured admin auth audit logs with `req_id` correlation and reason tags.
- Added data-plane HTTP `/metrics` exporter on `DATA_PLANE_METRICS_PORT`.
- Added metrics renderer unit test and validated Rust suite (`cargo test` => 3 passed).
- Reused persistent gRPC channel for data-plane fallback calls to control-plane.
- Added fallback timeout and fallback error counters for control-plane lookup failures.
- Added configurable fallback timeout (`CONTROL_PLANE_FALLBACK_TIMEOUT_MS`) and fallback success counters.
- Improved evaluator `IN` handling for mixed JSON scalar arrays.
- Added evaluator unit tests for AND/OR/NOT and numeric semantics.
- Standardized control-plane JSON error/success responses with `error.code`, `error.message`, and `error.request_id`.
- Added data-plane `/health` and `/ready` endpoints on metrics HTTP server.
- Centralized control-plane JSON request decoding/validation in a shared helper.
- Added bounded data-plane gRPC request guardrails and invalid-request telemetry.
- Propagated `x-request-id` to control-plane fallback gRPC calls from data-plane.
- Added fallback latency aggregate/average telemetry for performance monitoring.
- Added AST depth guardrails in evaluator and SQL translator with deep-nesting tests.
- Added production data-plane startup guards (Redis PING check, timeout bounds, host/port validation).
- Enhanced observability endpoint UX with root discovery and structured health/readiness payloads.
- Added control-plane `/health` and dependency-aware `/ready` endpoints.
- Added centralized control-plane config validation for required settings and production API key policy.
- Added stricter production Redis host guard in data-plane startup.
- Refactored data-plane startup configuration into a centralized typed `config` module with validation and tests.
- Added data-plane APP_ENV allowlist validation and production `rediss://` Redis requirement.
- Added optional OpenTelemetry OTLP exporter path with safe stdout fallback when not configured.
- Added OTLP config validation guards and regression tests.
- Added OTEL trace sampling ratio support and production HTTPS-only OTLP endpoint guard.
- Added control-plane fallback retries/backoff guardrails with capped exponential strategy.
- Added trace context (`traceparent`) propagation compatibility on fallback gRPC requests.
- Added fallback retry telemetry and redacted policy logging to reduce sensitive identifier exposure.
- Rewrote comprehensive delta report in docs including field/function/flow transitions and Mermaid diagrams.
- Added trace metadata sanitation guards for `traceparent`, `tracestate`, and `baggage` propagation.
- Sanitized fallback error responses to avoid leaking internal upstream transport details.
- Added OTLP export timeout tuning via config guardrails for collector resiliency.
- Added strict W3C traceparent validation before cross-service trace metadata propagation.

Now:
- Continue iterative implementation for integration testing and OpenTelemetry exporter path.
- Continue iterative implementation for Go-side test coverage and OpenTelemetry sampling/secure transport profile.
- Continue iterative implementation for OTEL propagation compatibility and retry/backoff tuning.
- Continue iterative implementation for OTEL collector export resiliency and trace-context conformance checks.

Next:
- Add Go tests for handler validation and middleware behavior when toolchain is available.
- Add optional external metrics exporter path (Prometheus/OpenTelemetry).
- Add Go middleware tests for admin auth decision branches when toolchain is available.
- Add OTEL propagation interoperability and collector resiliency tuning tests.
- Add Go-side tests once toolchain is available for auth middleware and readiness handlers.


Open questions (UNCONFIRMED if needed):
- UNCONFIRMED: preferred auth mechanism for admin APIs (JWT vs API key).
- UNCONFIRMED: target observability stack (Prometheus/OpenTelemetry collector).

Working set (files/ids/commands):
- Modified files:
  - control-plane/internal/modules/abac/service.go
  - control-plane/internal/modules/tenant/handler.go
  - control-plane/internal/modules/rbac/handler.go
  - control-plane/internal/modules/abac/handler.go
  - data-plane/src/metrics/http.rs
  - control-plane/internal/core/health/handlers.go
  - control-plane/internal/core/config/config.go
  - control-plane/internal/core/httpx/request.go
  - data-plane/src/server/handlers.rs
  - data-plane/src/metrics/mod.rs
  - data-plane/src/main.rs
  - .env.example
  - data-plane/src/metrics/http.rs
  - data-plane/Cargo.toml
  - data-plane/src/server/handlers.rs
  - data-plane/src/translator/mapping.rs
  - data-plane/src/translator/sql_builder.rs
  - data-plane/src/cache/invalidation.rs
  - .agent/AGENTS.md
  - control-plane/internal/core/security/auth.go
  - control-plane/internal/core/config/config.go
  - .env.example
  - README.md
  - docs/08-improve-implementation-roadmap.md
  - control-plane/internal/core/security/metrics.go
  - data-plane/src/metrics/mod.rs
  - control-plane/internal/core/httpx/response.go
  - control-plane/internal/modules/tenant/handler.go
  - control-plane/internal/modules/rbac/handler.go
  - control-plane/internal/modules/abac/handler.go
  - data-plane/src/main.rs
  - data-plane/src/metrics/http.rs
  - data-plane/src/server/handlers.rs
  - data-plane/src/metrics/mod.rs
  - data-plane/src/config.rs
  - .env.example
  - README.md
  - docs/08-improve-implementation-roadmap.md
  - data-plane/src/observability.rs
  - data-plane/Cargo.toml
  - data-plane/src/config.rs
  - data-plane/src/server/handlers.rs
  - data-plane/src/metrics/mod.rs
  - data-plane/src/main.rs
  - docs/09-improve-branch-delta-report.md
  - docs/README.md
  - data-plane/src/server/handlers.rs
  - data-plane/src/observability.rs
  - data-plane/src/config.rs
- Commands:
  - `cargo test` (pass, includes 33 tests)
  - `go test ./...` (blocked: go not installed)
