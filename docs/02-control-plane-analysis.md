# 02. Phân tích chi tiết Control Plane (Go)

## 1) Entry point và startup lifecycle
File chính: `control-plane/cmd/server/main.go`.

### Trình tự startup
```mermaid
flowchart TD
    A[Load config] --> B[Init zap logger]
    B --> C[Connect PostgreSQL pgxpool]
    C --> D[Run DB migrations]
    D --> E[Connect Redis]
    E --> F[Wire modules: tenant/rbac/abac]
    F --> G[Mount REST routes chi]
    G --> H[Start gRPC server]
    H --> I[Start HTTP server]
    I --> J[Wait SIGINT/SIGTERM]
    J --> K[Graceful shutdown HTTP + gRPC]
```

### Ý nghĩa thực tế
- Hệ thống fail fast khi DB/Redis không sẵn sàng.
- Migration chạy ngay lúc boot giúp môi trường mới lên nhanh.
- Có graceful shutdown để giảm request fail khi deploy rolling.

## 2) Cấu trúc module (Router → Service → Repository)
- **Handler**: parse request/response HTTP.
- **Service**: validation + nghiệp vụ.
- **Repository**: truy cập Postgres bằng câu lệnh SQL tham số hóa.

Đây là kiến trúc clean đơn giản (KISS), dễ test từng layer độc lập.

## 3) Chi tiết từng module

### 3.1 Tenant module
- Files: `tenant/handler.go`, `tenant/service.go`, `tenant/repository.go`.
- API:
  - `POST /api/v1/tenants`
  - `GET /api/v1/tenants/{tenantID}`
- Validation cơ bản ở service (`id`, `name` bắt buộc).
- Repository dùng SQL `$1..$n` nên chống SQL injection ở mức query builder thủ công.

### 3.2 RBAC module
- Files: `rbac/handler.go`, `rbac/service.go`, `rbac/repository.go`.
- API:
  - `POST /api/v1/roles`
  - `POST /api/v1/roles/{roleID}/permissions`
- Service enforce required fields (`id`, `tenant_id`, `name`, `resource`, `action`).
- Bảng `role_permissions` dùng primary key tổng hợp để tránh trùng permission cùng role.

### 3.3 ABAC module
- Files: `abac/handler.go`, `abac/service.go`, `abac/repository.go`, `abac/grpc_server.go`.
- API REST:
  - `POST /api/v1/policies`
  - `GET /api/v1/policies/{policyID}`
  - `DELETE /api/v1/policies/{policyID}`
- API gRPC nội bộ:
  - `ControlPlaneInternalService/GetPolicies`

#### Luồng tạo policy
```mermaid
sequenceDiagram
    participant Admin as Admin API Caller
    participant H as ABAC Handler
    participant S as ABAC Service
    participant R as ABAC Repository
    participant PG as PostgreSQL
    participant Redis as Redis PubSub

    Admin->>H: POST /policies (JSON)
    H->>S: CreatePolicy(ctx, req)
    S->>R: Create(policy)
    R->>PG: UPSERT policies
    PG-->>R: OK
    R-->>S: OK
    S->>Redis: publish authz:cache_invalidation {policy_id}
    S-->>H: OK
    H-->>Admin: 201 Created
```

## 4) Config, DB, Migration, Logging
- `config/config.go`: đọc `.env` + env vars bằng `viper`, có default port/env.
- `db/neon.go`: cấu hình `pgxpool`, `MaxConns=50`, `MinConns=1`, ping healthcheck.
- `db/migrate.go`: chạy `golang-migrate` từ `internal/migrations`.
- `logger/zap.go`: structured logging + middleware gắn `req_id`, `method`, `path`, `status`, `latency`.

## 5) Security points trong Control Plane
- Không hardcode secret ở code runtime (dùng env cho DB/Redis URL).
- SQL dùng placeholder `$1` nên tránh injection khi query từ input.
- `GetPolicies` chỉ trả AST theo `policy_id`, không expose SQL thô.
- Request ID middleware giúp truy vết sự cố xuyên service.

## 6) Performance points trong Control Plane
- pgxpool giảm overhead tạo connection liên tục.
- Redis publish event giúp data plane tự invalidation, giảm truy vấn DB lặp.
- Migrations theo file version giúp thay đổi schema có kiểm soát.

## 7) Gaps cần cải thiện (quan trọng)
- Validation mới ở mức required fields; chưa có schema validation chặt cho `condition_ast`.
- Một số `Publish` error đang bỏ qua (`_ = ...Err()`), có thể mất tín hiệu invalidation mà không cảnh báo.
- REST error mapping còn chung chung (nhiều trường hợp trả 500 thay vì 4xx domain-specific).

---

## Liên kết kiến thức
- Luồng runtime phía Rust: [03-data-plane-analysis.md](03-data-plane-analysis.md)
- Checklist bảo mật/tối ưu: [05-security-performance-review.md](05-security-performance-review.md)
- Cú pháp Go/gRPC/SQL đang dùng: [06-concepts-syntax-glossary.md](06-concepts-syntax-glossary.md)
