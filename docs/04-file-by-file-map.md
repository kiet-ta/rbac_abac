# 04. Bản đồ phân tích theo từng file

## 1) Contracts
| File | Vai trò | Input/Output chính | Ghi chú kỹ thuật |
|---|---|---|---|
| `contracts/authz_ast.proto` | Hợp đồng dữ liệu/service dùng chung Go ↔ Rust | `CheckPermission`, `TranslateAST`, `GetPolicies` | Dùng `oneof` để mô hình AST linh hoạt, tránh enum/object drift giữa 2 ngôn ngữ |

## 2) Control Plane core
| File | Vai trò | Điểm nổi bật |
|---|---|---|
| `control-plane/cmd/server/main.go` | Bootstrap toàn hệ thống Go | Wiring đầy đủ config/logger/db/redis/http/grpc + graceful shutdown |
| `control-plane/internal/core/config/config.go` | Load config | `viper` + default values, hỗ trợ `.env` và env vars |
| `control-plane/internal/core/db/neon.go` | Tạo pgx pool | Tối ưu pool cho Postgres/Neon, ping healthcheck |
| `control-plane/internal/core/db/migrate.go` | Chạy migration | `golang-migrate`, chấp nhận `ErrNoChange` |
| `control-plane/internal/core/logger/zap.go` | Logger + HTTP middleware | Structured logging, correlation `req_id` |

## 3) Control Plane modules

### Tenant
| File | Vai trò | API/Query |
|---|---|---|
| `tenant/handler.go` | HTTP handler | POST create tenant, GET tenant by ID |
| `tenant/service.go` | Nghiệp vụ/validation | required `ID`, `Name`; status mặc định `active` |
| `tenant/repository.go` | DB I/O | INSERT/SELECT theo `id` |

### RBAC
| File | Vai trò | API/Query |
|---|---|---|
| `rbac/handler.go` | HTTP handler | POST create role, POST add permission |
| `rbac/service.go` | Nghiệp vụ/validation | required fields cho role & permission |
| `rbac/repository.go` | DB I/O | INSERT role, INSERT permission, SELECT permissions |

### ABAC
| File | Vai trò | API/Query |
|---|---|---|
| `abac/handler.go` | HTTP handler | POST/GET/DELETE policy |
| `abac/service.go` | Nghiệp vụ + publish invalidation | Upsert policy, delete policy, publish Redis event |
| `abac/repository.go` | DB I/O | UPSERT/SELECT/DELETE bảng policies |
| `abac/grpc_server.go` | gRPC nội bộ cho data plane | `GetPolicies` + `protojson.Unmarshal` JSONB AST |

## 4) Migrations
| File | Vai trò | DDL chính |
|---|---|---|
| `001_create_tenants.up.sql` | Tạo bảng tenants | PK UUID + created_at |
| `002_create_roles.up.sql` | Tạo roles/role_permissions | FK cascade + composite PK permission |
| `003_create_policies.up.sql` | Tạo policies | JSONB + GIN index cho AST |
| `*.down.sql` | Rollback | Drop theo thứ tự an toàn |

## 5) Data Plane runtime
| File | Vai trò | Điểm nổi bật |
|---|---|---|
| `data-plane/src/main.rs` | Bootstrap Rust service | init tracing, cache layers, invalidation task, gRPC server |
| `data-plane/src/server/handlers.rs` | Implement DataPlane gRPC service | dual-layer cache strategy + fallback control plane |
| `data-plane/src/cache/l1_moka.rs` | L1 cache wrapper | TTL + capacity, async API |
| `data-plane/src/cache/l2_redis.rs` | L2 cache wrapper | serialize AST JSON, key prefix `authz:policy:` |
| `data-plane/src/cache/invalidation.rs` | Redis Pub/Sub subscriber | evict L1 + L2 theo event |
| `data-plane/src/engine/evaluator.rs` | AST in-memory evaluator | recursive boolean logic + numeric/string operators |
| `data-plane/src/translator/mapping.rs` | Whitelist field mapping | logical field → cột vật lý |
| `data-plane/src/translator/sql_builder.rs` | AST → SQL condition | `sea-query` + bind values an toàn |

## 6) Build/ops files
| File | Vai trò |
|---|---|
| `control-plane/go.mod` | Dependencies Go |
| `control-plane/Makefile` | build/run/test/lint/migration/proto commands |
| `data-plane/Cargo.toml` | Dependencies Rust |
| `data-plane/build.rs` | Generate protobuf Rust types qua `tonic-build` |
| `docker-compose.yml` | Local Postgres + Redis |
| `.env.example` | Mẫu biến môi trường |

## 7) Dependency flow theo file
```mermaid
flowchart LR
    Proto[contracts/authz_ast.proto] --> GoGrpc[abac/grpc_server.go]
    Proto --> RustGrpc[server/handlers.rs]

    MainGo[cmd/server/main.go] --> TenantFiles[tenant/*]
    MainGo --> RbacFiles[rbac/*]
    MainGo --> AbacFiles[abac/*]

    MainRust[src/main.rs] --> Handler[server/handlers.rs]
    Handler --> L1[cache/l1_moka.rs]
    Handler --> L2[cache/l2_redis.rs]
    Handler --> Eval[engine/evaluator.rs]
    Handler --> SQL[translator/sql_builder.rs]
```

---

## Liên kết kiến thức
- Tổng quan kiến trúc: [01-overview-architecture.md](01-overview-architecture.md)
- Chi tiết Go: [02-control-plane-analysis.md](02-control-plane-analysis.md)
- Chi tiết Rust: [03-data-plane-analysis.md](03-data-plane-analysis.md)
- Thuật ngữ/cú pháp: [06-concepts-syntax-glossary.md](06-concepts-syntax-glossary.md)
