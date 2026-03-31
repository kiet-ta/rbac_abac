# 03. Phân tích chi tiết Data Plane (Rust)

## 1) Vai trò runtime
Data plane là lớp đánh giá quyền tốc độ cao:
- Nhận gRPC `CheckPermission` và `TranslateAST`.
- Dùng cache L1 (Moka) + L2 (Redis) trước khi gọi control plane.
- Đảm bảo chỉ field hợp lệ mới được translate sang SQL.

## 2) Startup và wiring
File chính: `data-plane/src/main.rs`.

```mermaid
flowchart TD
    A[Init tracing subscriber] --> B[Create L1 Moka cache]
    B --> C[Init Redis client/L2 wrapper]
    C --> D[Build Go gRPC URL]
    D --> E[Spawn invalidation subscriber task]
    E --> F[Create AuthzServiceHandler]
    F --> G[Start Tonic gRPC Server]
    G --> H[Wait Ctrl+C/SIGTERM]
    H --> I[Graceful shutdown]
```

## 3) CheckPermission flow (chi tiết)
File chính: `data-plane/src/server/handlers.rs`.

```mermaid
sequenceDiagram
    participant Caller as Upstream Service
    participant DP as DataPlane check_permission
    participant L1 as Moka
    participant L2 as Redis
    participant CP as Go Control Plane gRPC
    participant EV as AST Evaluator

    Caller->>DP: CheckPermission(policy_id, context)
    DP->>L1: get(policy_id)
    alt L1 hit
        L1-->>DP: AST
    else L1 miss
        DP->>L2: get(policy_id)
        alt L2 hit
            L2-->>DP: AST
            DP->>L1: set(policy_id, AST)
        else L2 miss
            DP->>CP: GetPolicies(policy_id)
            CP-->>DP: AST
            DP->>L1: set(policy_id, AST)
            DP->>L2: set(policy_id, AST)
        end
    end
    DP->>EV: evaluate_ast(AST, context)
    EV-->>DP: allowed/denied
    DP-->>Caller: CheckPermissionResponse
```

## 4) TranslateAST flow
File chính: `data-plane/src/translator/sql_builder.rs`.

```mermaid
flowchart TD
    A[Receive AST] --> B[Validate node exists]
    B --> C[Recursively build Condition]
    C --> D[For Comparison: map logical field to whitelisted column]
    D --> E{Operator type}
    E -->|Eq/Neq| F[Bind scalar]
    E -->|In| G[Parse JSON array + bind list]
    E -->|Gt/Lt/Gte/Lte| H[Parse numeric + bind]
    F --> I[sea-query build Postgres SQL + params]
    G --> I
    H --> I
    I --> J[Return sql_where_clause + parameters]
```

## 5) Cache invalidation
File chính: `data-plane/src/cache/invalidation.rs`.
- Subscribe channel `authz:cache_invalidation`.
- Nhận payload `{ "policy_id": "..." }`.
- Evict đồng thời:
  - L1: `moka.invalidate`
  - L2: `DEL authz:policy:{id}`

Luồng này làm giảm stale policy sau khi control plane cập nhật dữ liệu.

## 6) Engine evaluator
File chính: `data-plane/src/engine/evaluator.rs`.
- Duyệt AST theo đệ quy (`And`, `Or`, `Not`, `Comparison`).
- `IN`: parse `comp.value` như JSON array.
- Toán tử số: parse `f64` cho cả context value và target value.

### Ưu điểm
- Không cần DB round-trip cho check logic thuần AST.
- Behavior rõ ràng cho edge case (`node` rỗng => `false`).

### Lưu ý
- Context hiện là `HashMap<String, String>`, nên cần chuẩn hóa kiểu ở upstream để tránh parse fail số.

## 7) Security points trong Data Plane
- Có whitelist field mapping (`map_field_to_column`) trước khi build SQL.
- Operator không hợp lệ bị chặn (`Unknown`).
- SQL được build qua `sea-query` với binding values, giảm nguy cơ injection.
- Correlation id (`x-request-id`) được lấy từ metadata gRPC để trace log.

## 8) Performance points trong Data Plane
- L1 in-memory TTL 5 phút cho hot policy.
- L2 Redis TTL 1 giờ cho chia sẻ cache giữa instances.
- Chiến lược read-through cache + async invalidation giúp latency thấp và dữ liệu sớm nhất có thể.
- Tách evaluator in-memory giúp throughput cao cho check permission.

## 9) Gaps cần cải thiện
- `ControlPlaneInternalServiceClient::connect` hiện khởi tạo theo request cache miss; nên pool/reuse channel.
- Một số thao tác Redis lỗi trả `None`/`return` im lặng, thiếu metric để phát hiện suy giảm cache layer.
- Thiếu circuit breaker/retry policy cho gRPC fallback.

---

## Liên kết kiến thức
- Bản đồ file toàn dự án: [04-file-by-file-map.md](04-file-by-file-map.md)
- Security/performance checklist: [05-security-performance-review.md](05-security-performance-review.md)
- Khái niệm AST/tonic/sea-query: [06-concepts-syntax-glossary.md](06-concepts-syntax-glossary.md)
