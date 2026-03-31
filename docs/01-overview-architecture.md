# 01. Tổng quan kiến trúc hệ thống

## 1) Bài toán hệ thống giải quyết
AuthZ Engine tách **Control Plane** và **Data Plane** để cân bằng hai mục tiêu thường mâu thuẫn:
- Quản trị policy linh hoạt (CRUD, migration, observability).
- Đánh giá quyền cực nhanh ở runtime (cache nhiều tầng, giảm round-trip DB).

## 2) Kiến trúc tổng thể
```mermaid
flowchart LR
    Client[Client / API Gateway] -->|gRPC CheckPermission| DP[Rust Data Plane]
    Admin[Admin Console / DevOps] -->|REST CRUD| CP[Go Control Plane]

    CP -->|SQL| PG[(PostgreSQL)]
    CP -->|Publish invalidation| R[(Redis Pub/Sub + Cache)]

    DP -->|L1 cache| L1[(Moka Memory)]
    DP -->|L2 cache| R
    DP -->|Cache miss gRPC| CP

    PG -->|Stores policies/roles/tenants| PG
```

## 3) Trách nhiệm từng layer
- **Contracts (Proto):** định nghĩa AST, request/response, và service contract dùng chung.
- **Control Plane (Go):** quản trị tenant/role/policy, ghi Postgres, phát sự kiện invalidation lên Redis, expose gRPC nội bộ cho data plane.
- **Data Plane (Rust):** xử lý check permission, translate AST sang SQL WHERE, cache L1/L2, fallback gọi control plane khi cache miss.

## 4) Luồng nghiệp vụ cốt lõi (high-level)
```mermaid
flowchart TD
    A[Policy created/updated in Control Plane] --> B[Persist to PostgreSQL]
    B --> C[Publish authz:cache_invalidation to Redis]
    C --> D[Data Plane subscriber receives event]
    D --> E[Evict key from L1 + L2]
    E --> F[Next check permission triggers cache refill]
```

## 5) Điểm mạnh kiến trúc
- **Decoupling:** phần admin và runtime tách bạch, dễ scale độc lập.
- **Low latency path:** đa số request đi qua cache, không phải vào DB trực tiếp.
- **Strong contract:** dùng proto làm source-of-truth, giảm drift giữa Go và Rust.
- **Operational clarity:** có structured logging, request ID propagation ở luồng gRPC check.

## 6) Rủi ro kiến trúc cần biết
- Nếu Redis lỗi: invalidation có thể không phát/nhận được, gây stale cache tạm thời.
- Nếu mapping field ở data plane thiếu/sai: `TranslateAST` từ chối request để tránh SQL injection, nhưng có thể gây false negative.
- Nếu policy JSON không đúng schema AST: gRPC nội bộ có thể fail khi `protojson.Unmarshal`.

---

## Liên kết kiến thức
- Phân tích Go control plane: [02-control-plane-analysis.md](02-control-plane-analysis.md)
- Phân tích Rust data plane: [03-data-plane-analysis.md](03-data-plane-analysis.md)
- Security & performance checklist: [05-security-performance-review.md](05-security-performance-review.md)
- Glossary khái niệm/cú pháp: [06-concepts-syntax-glossary.md](06-concepts-syntax-glossary.md)
