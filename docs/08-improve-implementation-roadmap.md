# 08. Improve Branch Implementation Roadmap

## Scope
Roadmap for branch `improve` to progressively harden:
- Security
- Scalability
- Maintainability
- Performance
- Operator UX / Developer UX

## Cycle model
Each cycle uses:
- `deep-review`
- `explain-architect`
- `backend-development`
- `databases`
- `skill-security-analyzer`
- `docs-write`
- `mermaidjs-v11`

## Phase P0 (Critical)
1. Admin API authentication and authorization
2. Rate limiting and basic abuse protection
3. Strong AST schema validation at Control Plane boundary
4. TLS/mTLS for internal gRPC in production profile
5. Invalidation publish reliability (retry + observability)

## Phase P1 (High)
1. Reuse gRPC channels and add circuit breaker for fallback
2. Add metrics (L1/L2 hit ratio, fallback rate, invalidation lag)
3. Add test suites:
   - evaluator + translator unit tests
   - HTTP handler validation tests
   - contract compatibility tests

## Phase P2 (Optimization)
1. Typed context model (reduce string parsing overhead)
2. Benchmark + profiling for AST depth/width edge cases
3. Tenant-level partition/sharding strategy proposal
4. Admin Console MVP for policy debug and decision tracing

## Delivery guardrails
- No cross-module DB query violations.
- Contract compatibility with `contracts/authz_ast.proto`.
- No silent failures in critical paths.
- Every cycle updates:
  - `CONTINUITY.md`
  - this roadmap
  - relevant technical docs

## Current cycle status
- Completed:
  - Hardened JSON input handling in Go handlers.
  - Removed silent invalidation failures in Go ABAC service.
  - Fixed Rust data-plane compile/runtime issues and validated with `cargo test`.
  - Added control-plane request throttling, timeout middleware, and secure response headers.
  - Added configurable admin API key middleware (`X-Admin-API-Key`) and production guard for missing key.
  - Added Rust unit tests for SQL translator happy-path and unknown-field rejection.
  - Added control-plane `/metrics` endpoint with admin auth counters.
  - Added data-plane in-process counters and periodic metrics snapshot logs.
  - Added structured admin auth audit logs with `req_id` correlation and reason tagging (`disabled`, `missing_key`, `invalid_key`, `authorized`).
  - Added data-plane HTTP `/metrics` exporter (`DATA_PLANE_METRICS_PORT`) with Prometheus-style output.
  - Reused persistent gRPC channel for data-plane fallback calls (removed reconnect-per-request pattern).
  - Added fallback timeout and fallback error counters for control-plane lookup failures.
  - Added configurable fallback timeout (`CONTROL_PLANE_FALLBACK_TIMEOUT_MS`) and fallback success counters.
  - Improved evaluator `IN` operator handling for mixed JSON scalar arrays.
  - Added evaluator unit tests for logical and numeric policy semantics.
  - Standardized control-plane API error/success response structure for better client UX and troubleshooting.
  - Added data-plane `/health` and `/ready` probe endpoints for operational UX and deployment safety.
  - Centralized control-plane JSON request decoding/validation to reduce duplication and enforce consistent input guards.
  - Added data-plane gRPC request guardrails (bounded IDs/context) and invalid-request telemetry.
  - Propagated `x-request-id` from data-plane requests to control-plane fallback gRPC calls.
  - Added fallback latency aggregate metrics and exported average latency gauge.
  - Added AST depth guardrails in evaluator and SQL translation to prevent recursion abuse.
  - Added regression tests for deep AST rejection/denial behavior.
  - Added production-oriented data-plane startup validation (Redis connectivity, timeout bounds, host/port sanity checks).
  - Improved data-plane observability UX with root endpoint discovery and structured probe payloads (`service`, `status`, `uptime_seconds`).
  - Added control-plane `/health` and dependency-aware `/ready` endpoints for production readiness checks.
  - Added centralized control-plane config validation (required env checks + production API key requirement).
  - Added stricter production Redis host guard in data-plane startup validation.
  - Refactored data-plane startup settings into a centralized typed config module with validation tests.
  - Hardened data-plane config rules with APP_ENV allowlist validation and mandatory `rediss://` Redis in production.
  - Implemented optional OTLP tracing exporter path with startup-safe fallback to stdout tracing.
  - Added OTLP config validation (`OTEL_EXPORTER_OTLP_ENDPOINT` scheme + non-empty `OTEL_SERVICE_NAME`) and regression tests.
  - Added configurable OTEL trace sampling ratio and production-safe HTTPS-only OTLP endpoint guard.
  - Added configurable control-plane fallback retries/backoff with capped exponential delay.
  - Added fallback retry telemetry and `traceparent` propagation compatibility to control-plane fallback gRPC.
  - Reduced potential sensitive log exposure by logging policy references in redacted/truncated form.
  - Rewrote full detailed delta report in docs with field/function/flow transitions and Mermaid diagrams.
  - Added trace metadata sanitation guards for `traceparent`/`tracestate`/`baggage` before fallback propagation.
  - Sanitized fallback error responses to avoid exposing internal transport details to callers.
  - Added configurable OTLP export timeout tuning with bounded validation for collector resiliency.
  - Added strict W3C `traceparent` format validation before cross-service propagation.
- Blocked:
  - Go runtime validation blocked in this environment (`go` not installed).

## Next cycle focus
1. Add integration tests for control-plane handler validation paths once Go toolchain is available.
2. Add middleware tests for admin auth (`disabled`, `missing_key`, `invalid_key`, `authorized`) once Go toolchain is available.
3. Add OTEL collector export retry/backoff tuning profile and trace-context conformance integration tests.
