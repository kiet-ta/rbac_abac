# 09. Improve branch delta report (chi tiết thay đổi)

## Mục tiêu tài liệu
Tài liệu này ghi lại **toàn bộ thay đổi chính** đã triển khai trên nhánh `improve`, tập trung vào:
- Security (không lộ thông tin nhạy cảm)
- Scalability
- Maintainability
- Performance
- UI/UX theo heuristic cho API/operator
- Production readiness

Phạm vi: mapping chi tiết theo `field`, `function`, `flow`, và dependency vận hành.

---

## 1) Tổng quan tiến hóa kiến trúc

```mermaid
flowchart LR
    A[Baseline] --> B[Input hardening + API security]
    B --> C[Observability + Health/Ready]
    C --> D[Typed config + Production guards]
    D --> E[OTLP optional tracing + secure sampling]
    E --> F[Fallback resiliency retry/backoff + traceparent]
    F --> G[Current state: production-oriented runtime]
```

```mermaid
sequenceDiagram
    autonumber
    participant Client as Client
    participant DP as Data Plane
    participant CP as Control Plane
    participant Redis as Redis

    Client->>DP: CheckPermission + x-request-id + traceparent
    DP->>DP: validate request bounds
    DP->>DP: L1/L2 lookup
    alt cache miss
      DP->>CP: GetPolicies (timeout + retry/backoff)
      CP-->>DP: policy AST
      DP->>Redis: write L2 cache
    end
    DP-->>Client: allow/deny (stable response path)
```

---

## 2) Field-level delta (from -> to)

## 2.1 Data-plane `AppConfig`
File: [AuthZEngine/authz-engine-monorepo/data-plane/src/config.rs](AuthZEngine/authz-engine-monorepo/data-plane/src/config.rs)

| Field | Before | After | Ý nghĩa vận hành |
|---|---|---|---|
| `app_env` | chưa chuẩn hóa nghiêm | normalize lowercase + allowlist (`development/test/staging/production`) | tránh drift môi trường |
| `control_plane_grpc_host` | implicit localhost trong flow cũ | field cấu hình rõ ràng | tách rời topology theo môi trường |
| `control_plane_fallback_timeout_ms` | parse trực tiếp ở `main.rs` | đưa vào config typed + bounds `100..10000` | an toàn timeout production |
| `data_plane_grpc_port` | parse rải rác | central typed field | maintainable |
| `data_plane_metrics_port` | parse rải rác | central typed field + check khác cổng gRPC | tránh conflict runtime |
| `otel_exporter_otlp_endpoint` | không có | optional endpoint | mở rộng observability |
| `otel_service_name` | không có | optional service name (default `authz-data-plane`) | chuẩn hóa trace attributes |
| `otel_traces_sampler_ratio` | không có | new, range `[0.0..1.0]` | kiểm soát chi phí trace |
| `otel_export_timeout_ms` | không có | new, range `100..30000` | tránh exporter treo gây ảnh hưởng runtime |
| `control_plane_fallback_retries` | không có | new, range `0..5` | tăng resilience |
| `control_plane_fallback_backoff_ms` | không có | new, range `10..2000` | chống retry storm |

### Security guards mới theo field
- `REDIS_URL` phải có scheme `redis://` hoặc `rediss://`.
- Production bắt buộc:
  - không dùng localhost cho control-plane host.
  - không dùng localhost/127.0.0.1 cho Redis.
  - Redis phải dùng `rediss://`.
  - nếu có OTLP endpoint thì phải dùng `https://`.

## 2.2 Control-plane `AppConfig`
File: [AuthZEngine/authz-engine-monorepo/control-plane/internal/core/config/config.go](AuthZEngine/authz-engine-monorepo/control-plane/internal/core/config/config.go)

| Field | Before | After |
|---|---|---|
| `AdminAPIKey` | có load nhưng kiểm tra rải rác | kiểm tra qua `Validate()` + enforce trong production |
| `DatabaseURL/RedisURL/HTTPPort/GRPCPort` | có default/load | thêm validate required rõ ràng |

---

## 3) Function-level delta (from -> to)

## 3.1 Data-plane startup
File: [AuthZEngine/authz-engine-monorepo/data-plane/src/main.rs](AuthZEngine/authz-engine-monorepo/data-plane/src/main.rs)

| Function/flow | Before | After |
|---|---|---|
| `main()` config loading | parse env rời rạc trong `main()` | gọi `AppConfig::from_env()` typed + validate sớm |
| tracing init | `tracing_subscriber::fmt()` đơn giản | `init_tracing()` qua [observability.rs](AuthZEngine/authz-engine-monorepo/data-plane/src/observability.rs), hỗ trợ stdout/OTLP |
| handler wiring | `AuthzServiceHandler::new(...timeout)` | `AuthzServiceHandler::new(...timeout,retries,backoff)` |
| metrics snapshot log | chưa có retry counter | thêm `cache_fallback_retry_total` |
| shutdown | shutdown cơ bản | thêm `shutdown_tracing()` cho OTEL provider |

## 3.2 Data-plane fallback logic
File: [AuthZEngine/authz-engine-monorepo/data-plane/src/server/handlers.rs](AuthZEngine/authz-engine-monorepo/data-plane/src/server/handlers.rs)

| Symbol | Before | After |
|---|---|---|
| `AuthzServiceHandler` fields | `l1_cache`,`l2_cache`,`control_plane_channel`,`fallback_timeout` | + `fallback_retries`,`fallback_backoff_ms` |
| `new()` signature | nhận timeout | nhận timeout + retry + backoff |
| `fetch_policy_ast()` | single fallback attempt | fallback có retry/backoff có cap |
| request propagation | chỉ `x-request-id` | thêm `traceparent` propagation |
| trace context propagation | chưa có guard độ dài | sanitize `traceparent`/`tracestate`/`baggage` theo max length trước khi forward |
| traceparent conformance | chỉ pass-through theo metadata | validate format W3C `version-traceid-spanid-flags` trước khi forward |
| policy logging | log trực tiếp policy id | dùng `safe_policy_ref()` (redacted/truncated) |
| fallback error message | trả lỗi chứa chi tiết upstream | trả lỗi generic `Control plane fallback unavailable`, giữ chi tiết ở log nội bộ |
| retry decision | chưa có | `should_retry()` theo gRPC status class |
| backoff | chưa có | `backoff_for_attempt()` exponential capped |

## 3.3 Metrics layer
File: [AuthZEngine/authz-engine-monorepo/data-plane/src/metrics/mod.rs](AuthZEngine/authz-engine-monorepo/data-plane/src/metrics/mod.rs)

| Symbol | Before | After |
|---|---|---|
| `MetricsSnapshot` | chưa có retry metric | thêm `cache_fallback_retry_total` |
| Counter set | fallback total/success/error | + `inc_cache_fallback_retry()` |
| Prometheus output | chưa có retry metric | thêm `authz_data_plane_cache_fallback_retry_total` |
| tests | kiểm tra metric cũ | thêm assertion cho retry metric |

## 3.4 Observability module
File: [AuthZEngine/authz-engine-monorepo/data-plane/src/observability.rs](AuthZEngine/authz-engine-monorepo/data-plane/src/observability.rs)

| Symbol | Vai trò mới |
|---|---|
| `TracingMode` | phân biệt `Stdout` vs `Otlp` |
| `init_tracing()` | khởi tạo tracing theo config, inject `service.name`, sampler ratio |
| `init_tracing()` exporter timeout | timeout mặc định thư viện | timeout chủ động theo `otel_export_timeout_ms` |
| `shutdown_tracing()` | đóng OTEL provider an toàn khi shutdown |

## 3.5 Control-plane health/readiness
File: [AuthZEngine/authz-engine-monorepo/control-plane/internal/core/health/handlers.go](AuthZEngine/authz-engine-monorepo/control-plane/internal/core/health/handlers.go)

| Endpoint | Before | After |
|---|---|---|
| `/health` | chưa chuẩn hóa rõ service payload | trả JSON chuẩn service/status |
| `/ready` | chưa dependency-aware đầy đủ | ping Postgres + Redis, degraded nếu lỗi |

Router wiring: [AuthZEngine/authz-engine-monorepo/control-plane/cmd/server/main.go](AuthZEngine/authz-engine-monorepo/control-plane/cmd/server/main.go)

---

## 4) Luồng thay đổi chi tiết theo bước

## 4.1 CheckPermission flow (hiện tại)

```mermaid
flowchart TD
    A[Incoming CheckPermission] --> B[Extract x-request-id + traceparent]
    B --> C[Input guardrails]
    C -->|invalid| D[Reject invalid_argument + metric invalid_requests]
    C -->|valid| E[L1 cache]
    E -->|hit| F[Evaluate AST]
    E -->|miss| G[L2 cache]
    G -->|hit| H[Warm L1 + Evaluate]
    G -->|miss| I[Fallback call to CP]
    I --> J{Retryable error?}
    J -->|yes and attempts left| K[Backoff + retry]
    K --> I
    J -->|no or exhausted| L[Return internal error + fallback_error metric]
    I -->|success| M[Warm L1/L2]
    M --> F
    F --> N[Return allow/deny + metrics]
```

## 4.2 Tracing flow (stdout vs OTLP)

```mermaid
flowchart LR
    Cfg[AppConfig] --> E{OTEL endpoint set?}
    E -->|No| S[Stdout tracing layer]
    E -->|Yes| O[OTLP exporter + sampler ratio + service.name]
    O --> V{Production?}
    V -->|Yes| H[Enforce https endpoint]
    V -->|No| P[Allow http/https]
```

---

## 5) Security delta (không lộ thông tin nhạy cảm)

1. Policy log sanitization
- Dòng log policy chuyển từ log id đầy đủ sang `safe_policy_ref` (prefix + length).
- Giảm rủi ro lộ identifier đầy đủ trong log aggregation.
- File: [AuthZEngine/authz-engine-monorepo/data-plane/src/server/handlers.rs](AuthZEngine/authz-engine-monorepo/data-plane/src/server/handlers.rs)

1b. Fallback error sanitization
- Lỗi fallback trả cho caller không còn chứa raw transport error của upstream.
- Vẫn ghi log nội bộ theo structured fields (`code`, `message`) để phục vụ điều tra sự cố.
- File: [AuthZEngine/authz-engine-monorepo/data-plane/src/server/handlers.rs](AuthZEngine/authz-engine-monorepo/data-plane/src/server/handlers.rs)

2. Production transport guards
- Redis bắt buộc TLS (`rediss://`) trong production.
- OTLP endpoint bắt buộc `https://` trong production.
- File: [AuthZEngine/authz-engine-monorepo/data-plane/src/config.rs](AuthZEngine/authz-engine-monorepo/data-plane/src/config.rs)

3. Request validation hardened
- Bound length cho id/context; giới hạn số lượng context entries.
- Giảm attack surface dạng oversized payload.
- File: [AuthZEngine/authz-engine-monorepo/data-plane/src/server/handlers.rs](AuthZEngine/authz-engine-monorepo/data-plane/src/server/handlers.rs)

4. Trace metadata size guards
- Guard kích thước cho `traceparent`, `tracestate`, `baggage` trước khi propagate qua fallback gRPC.
- Tránh metadata abuse làm tăng memory/CPU chi phí không kiểm soát.
- File: [AuthZEngine/authz-engine-monorepo/data-plane/src/server/handlers.rs](AuthZEngine/authz-engine-monorepo/data-plane/src/server/handlers.rs)

5. Traceparent format conformance
- Chỉ propagate `traceparent` nếu hợp lệ theo dạng W3C (`2-32-16-2` hex segments, non-zero trace/span id).
- Giảm rủi ro trace poisoning và metadata lỗi lan truyền giữa services.
- File: [AuthZEngine/authz-engine-monorepo/data-plane/src/server/handlers.rs](AuthZEngine/authz-engine-monorepo/data-plane/src/server/handlers.rs)

---

## 6) Scalability + performance delta

- Retry/backoff cho fallback làm giảm transient failure impact.
- Reuse gRPC channel giữ chi phí kết nối thấp.
- Metrics bổ sung retry counter hỗ trợ capacity planning.
- Sampler ratio cho OTEL giúp cân bằng quan sát vs chi phí.
- Export timeout tuning cho OTEL giảm rủi ro exporter bị treo kéo dài.

Merit KPI đề xuất:
- retry rate: `cache_fallback_retry_total / cache_fallback_total`
- fallback success rate
- p95 fallback latency
- invalid request rate

---

## 7) Maintainability + UX heuristic delta

- Typed centralized config tách hẳn parsing/validation khỏi runtime business flow.
- Endpoint health/readiness có payload nhất quán cho operator UX.
- API error shape nhất quán (`error.code`, `error.message`, `error.request_id`).
- Docs/env được cập nhật đồng bộ sau mỗi cycle để giảm drift.

---

## 8) Test coverage delta

- Config tests tăng dần, hiện bao phủ:
  - production guards
  - OTLP scheme/service name/sampler ratio
  - fallback retries/backoff bounds
- Handler unit tests thêm:
  - `should_retry_transient_statuses`
  - `should_not_retry_client_errors`
  - `backoff_is_capped`
- Metrics test cập nhật metric retry

Trạng thái hiện tại:
- `cargo test`: pass 33 tests
- `go test`: blocked bởi thiếu Go toolchain trong môi trường hiện tại

---

## 9) File-by-file thay đổi trọng tâm

- [AuthZEngine/authz-engine-monorepo/data-plane/src/config.rs](AuthZEngine/authz-engine-monorepo/data-plane/src/config.rs)
- [AuthZEngine/authz-engine-monorepo/data-plane/src/observability.rs](AuthZEngine/authz-engine-monorepo/data-plane/src/observability.rs)
- [AuthZEngine/authz-engine-monorepo/data-plane/src/server/handlers.rs](AuthZEngine/authz-engine-monorepo/data-plane/src/server/handlers.rs)
- [AuthZEngine/authz-engine-monorepo/data-plane/src/metrics/mod.rs](AuthZEngine/authz-engine-monorepo/data-plane/src/metrics/mod.rs)
- [AuthZEngine/authz-engine-monorepo/data-plane/src/main.rs](AuthZEngine/authz-engine-monorepo/data-plane/src/main.rs)
- [AuthZEngine/authz-engine-monorepo/control-plane/internal/core/config/config.go](AuthZEngine/authz-engine-monorepo/control-plane/internal/core/config/config.go)
- [AuthZEngine/authz-engine-monorepo/control-plane/internal/core/health/handlers.go](AuthZEngine/authz-engine-monorepo/control-plane/internal/core/health/handlers.go)
- [AuthZEngine/authz-engine-monorepo/control-plane/cmd/server/main.go](AuthZEngine/authz-engine-monorepo/control-plane/cmd/server/main.go)
- [AuthZEngine/authz-engine-monorepo/.env.example](AuthZEngine/authz-engine-monorepo/.env.example)
- [AuthZEngine/authz-engine-monorepo/README.md](AuthZEngine/authz-engine-monorepo/README.md)

---

## 10) Delta map nhanh (symbol rename/evolution)

| Old | New |
|---|---|
| inline env parsing trong `main()` | typed loader `AppConfig::from_env()` |
| single fallback attempt | retry/backoff capped strategy |
| propagate `x-request-id` only | propagate `x-request-id` + `traceparent` |
| raw policy id logging | `safe_policy_ref()` redacted logging |
| no fallback retry metric | `authz_data_plane_cache_fallback_retry_total` |
| fixed tracing fmt | conditional stdout/OTLP with secure guards |
| fixed OTLP exporter timeout | configurable `OTEL_EXPORT_TIMEOUT_MS` with bounds |

---

## 11) Gợi ý cycle kế tiếp

1. Khi có Go toolchain: bổ sung unit/integration tests cho auth middleware + health/readiness.
2. Bổ sung OTEL exporter retry/backoff tuning profile ở collector side.
3. Viết trace-context conformance tests (W3C interop) cho ingress/egress metadata.
