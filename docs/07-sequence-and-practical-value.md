# 07. Sequence diagram và giá trị thực tế

## 1) Sequence end-to-end: request kiểm tra quyền
```mermaid
sequenceDiagram
    autonumber
    participant App as Business Service
    participant DP as Rust Data Plane
    participant L1 as Moka L1
    participant L2 as Redis L2
    participant CP as Go Control Plane
    participant PG as PostgreSQL

    App->>DP: CheckPermission(policy_id, context)
    DP->>L1: get(policy_id)
    alt L1 miss
        DP->>L2: get(policy_id)
        alt L2 miss
            DP->>CP: GetPolicies(policy_id)
            CP->>PG: SELECT policy by id
            PG-->>CP: policy row + condition_ast
            CP-->>DP: AST
            DP->>L1: set(policy)
            DP->>L2: set(policy)
        else L2 hit
            L2-->>DP: AST
            DP->>L1: set(policy)
        end
    else L1 hit
        L1-->>DP: AST
    end

    DP->>DP: evaluate_ast(ast, context)
    DP-->>App: allowed/denied + reason
```

## 2) Sequence cập nhật policy và đồng bộ cache
```mermaid
sequenceDiagram
    autonumber
    participant Admin as Admin Tool
    participant CP as Go Control Plane
    participant PG as PostgreSQL
    participant Redis as Redis Pub/Sub
    participant DP as Rust Data Plane

    Admin->>CP: POST /api/v1/policies
    CP->>PG: UPSERT policy
    PG-->>CP: OK
    CP->>Redis: publish invalidation(policy_id)
    Redis-->>DP: invalidation event
    DP->>DP: evict L1 + L2 key
    note over DP: Request kế tiếp sẽ refill cache từ CP nếu cần
```

## 3) Sequence TranslateAST cho data filtering
```mermaid
sequenceDiagram
    autonumber
    participant Caller as Upstream Query Service
    participant DP as Data Plane

    Caller->>DP: TranslateAST(ast, tenant_id)
    DP->>DP: validate node/operator/field mapping
    DP->>DP: build SQL condition via sea-query
    DP-->>Caller: sql_where_clause + parameters
```

## 4) Lợi ích thực tế cho doanh nghiệp
- **Giảm độ trễ kiểm tra quyền:** hot policies trả lời gần như tức thì từ L1 cache.
- **Giảm tải DB:** chỉ khi cache miss mới gọi control plane/DB.
- **Ổn định khi scale ngang:** nhiều data-plane instance vẫn đồng bộ nhờ Redis invalidation.
- **An toàn hơn khi build query động:** field whitelist + bind params hạn chế injection.
- **Dễ audit và vận hành:** request-id + span logs hỗ trợ truy vết sự cố nhanh.

## 5) Khi nào mô hình này phát huy tốt nhất
- Hệ thống multi-tenant có policy thay đổi thường xuyên.
- API gateway hoặc service mesh cần quyết định cho phép/từ chối với tần suất cao.
- Nghiệp vụ cần tách quyền quản trị policy khỏi quyền thực thi policy.

## 6) KPI gợi ý để đo hiệu quả
- p95/p99 latency của `CheckPermission`.
- L1 hit ratio, L2 hit ratio, fallback rate đến control plane.
- Invalidation delay (từ publish đến eviction complete).
- Error rate của Redis Pub/Sub và gRPC internal call.

---

## Liên kết kiến thức
- Tổng quan kiến trúc: [01-overview-architecture.md](01-overview-architecture.md)
- Security/performance: [05-security-performance-review.md](05-security-performance-review.md)
- Thuật ngữ và syntax: [06-concepts-syntax-glossary.md](06-concepts-syntax-glossary.md)
