# AGENTS Execution Playbook

## Objective
Run iterative, rule-compliant development cycles on branch `improve` focused on:
- Security
- Scalability
- Maintainability
- Performance
- Operator UX / Developer UX

## Mandatory skill/workflow routing (from AI_Docs)
For every cycle, select and apply:
- Workflow: `deep-review`
- Workflow: `explain-architect`
- Skill: `backend-development`
- Skill: `databases`
- Skill: `skill-security-analyzer`
- Skill: `docs-write`
- Skill: `mermaidjs-v11`
- Rules: `.agent/rules/project_rules.md`

## Development cycle (repeat)
1. Baseline check
   - Build/test current services.
   - Record blockers.
2. Plan
   - Create P0/P1/P2 scoped tasks.
   - Pick 1-3 highest impact tasks per cycle.
3. Implement
   - Keep diffs minimal and backward compatible.
   - No cross-module DB queries.
   - Keep contract aligned to `contracts/authz_ast.proto`.
4. Validate
   - Run compile/tests for touched components.
   - Verify no new silent failures.
5. Document
   - Update `CONTINUITY.md` and docs.
   - Add architectural notes and risks.

## Quality gates
- No hardcoded secrets.
- Input validation for public endpoints.
- Structured logs for important failures.
- Correlation ID propagation remains intact.
- Production-impacting changes documented.

## Current branch
- `improve`

## Iteration snapshot (latest)
- Completed:
   - Input validation hardening for Control Plane write handlers.
   - Silent failure removal for Redis invalidation publish.
   - HTTP throttling, timeout, and secure headers middleware.
   - Configurable API key auth for admin REST routes.
   - Rust SQL translator fixes + unit tests.
   - Control-plane `/metrics` endpoint for admin auth counters.
   - Data-plane metrics counters and periodic snapshot logs.
   - Structured admin auth audit logs with request correlation and reason tags.
   - Data-plane HTTP `/metrics` exporter on configurable port.
   - Data-plane gRPC fallback channel reuse + timeout/error counters.
   - Configurable fallback timeout and fallback success metrics.
   - Evaluator IN-operator robustness and expanded unit tests.
   - Standardized API response shape for control-plane handlers (heuristic UX consistency).
   - Data-plane health/readiness probe endpoints for operator UX.
   - Shared control-plane request decoder to enforce consistent security validation.
   - Data-plane gRPC input guardrails and invalid-request metrics.
   - Cross-service request ID propagation and fallback latency telemetry.
   - AST depth guardrails with regression tests for nested policy safety.
   - Data-plane production startup validation for safer deployments.
   - Observability endpoint UX improvements with discovery root and structured probes.
   - Control-plane liveness/readiness endpoints with dependency checks.
   - Centralized startup config validation and stricter production host guards.
   - Data-plane centralized typed config loader with validation tests.
   - Data-plane config hardening with APP_ENV allowlist and production `rediss://` Redis requirement.
   - Optional OpenTelemetry OTLP tracing exporter path with startup-safe stdout fallback.
   - OTLP config validation and regression tests (`OTEL_EXPORTER_OTLP_ENDPOINT`, `OTEL_SERVICE_NAME`).
   - OTEL sampling ratio support (`OTEL_TRACES_SAMPLER_RATIO`) and HTTPS-only OTLP endpoint policy in production.
   - Configurable fallback retries/backoff with capped exponential delay for control-plane fallback.
   - Trace context compatibility via `traceparent` propagation on fallback gRPC calls.
   - Redacted/truncated policy references in logs to reduce sensitive identifier exposure.
   - Rewrote detailed delta documentation in `docs/09-improve-branch-delta-report.md` with field/function/flow mapping and Mermaid diagrams.
   - Added W3C trace context sanitation (`traceparent`, `tracestate`) and bounded `baggage` propagation.
   - Sanitized fallback upstream errors returned to callers to avoid leaking internal transport details.
   - Added bounded OTLP export timeout tuning (`OTEL_EXPORT_TIMEOUT_MS`) for collector resiliency.
   - Added strict W3C `traceparent` format validation before fallback propagation.
- Next:
   - Go test coverage once toolchain is present.
   - Add OTEL collector export resiliency tuning and trace-context conformance checks.
