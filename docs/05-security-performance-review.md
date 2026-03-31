# 05. Security & Performance Review (chi tiết theo code)

## 1) Security controls đang có trong code

### 1.1 Input-to-SQL protection
- Control plane repository dùng placeholder `$1..$n` trong toàn bộ query viết tay.
- Data plane translator buộc field phải đi qua whitelist mapping trước khi tạo biểu thức SQL.
- `sea-query` dùng bind values thay vì nối chuỗi trực tiếp cho value.

### 1.2 Contract safety
- Proto định nghĩa chặt enum operator (`EQ`, `NEQ`, `IN`, `GT`, `LT`, `GTE`, `LTE`).
- `Operator::Unknown` bị từ chối ở evaluator/translator.

### 1.3 Observability and traceability
- Go HTTP middleware gắn `req_id`, status, latency.
- Rust đọc metadata `x-request-id` để tạo span cho `check_permission`/`translate_ast`.

### 1.4 Secret management
- App config lấy DB/Redis URL từ environment variables.
- Không có hardcoded secret trong source runtime.

## 2) Security gaps cần xử lý

### 2.1 Validation layer chưa đủ sâu
- `CreatePolicyRequest.ConditionAST` chưa validate schema AST đầy đủ ở control plane.
- Handler decode JSON trực tiếp, thiếu size limit và content-type guard.

### 2.2 Error handling còn "silent"
- Publish invalidation đang bỏ qua lỗi (`_ = ...Err()`).
- Redis get/set ở data plane swallow error và trả `None`, khó phân biệt cache miss thật hay infra error.

### 2.3 Transport security
- gRPC đang dùng endpoint local HTTP (`http://localhost:50051`), chưa có TLS/mTLS cho môi trường production.

### 2.4 Abuse protection
- Chưa thấy rate limiting, authN/authZ cho admin REST APIs trong control plane.

## 3) Performance mechanisms đang có

### 3.1 Multi-layer cache
- L1 Moka (in-process): tối ưu hot-path và giảm network call.
- L2 Redis (shared): chia sẻ cache giữa instance, giảm load control plane.
- Invalidation qua Pub/Sub giúp dữ liệu sớm đồng bộ sau thay đổi policy.

### 3.2 DB layer
- `pgxpool` giữ pool kết nối ổn định.
- Index theo `tenant_id`; GIN index cho JSONB AST.

### 3.3 CPU path
- Evaluator chạy in-memory, recursive traversal đơn giản.
- Không có IO trong bước tính toán logic AST (ngoài bước fetch policy).

## 4) Performance risks cần lưu ý
- Tạo gRPC client mỗi lần cache miss có thể tăng latency và alloc overhead.
- Mất tín hiệu invalidation có thể làm cache stale tới khi TTL hết.
- Parse số động (`f64`) trong evaluator có thể tốn CPU nếu context lớn và tần suất cao.

## 5) Khuyến nghị cải tiến ưu tiên

### Ưu tiên P0 (nên làm sớm)
1. Thêm schema validation cho AST ở control plane trước khi lưu DB.
2. Không bỏ qua lỗi publish invalidation; log + metric + retry chiến lược.
3. Thêm auth cho admin API (ít nhất API key nội bộ hoặc JWT).

### Ưu tiên P1
1. Reuse gRPC channel tới control plane trong data plane.
2. Bổ sung metrics: cache hit ratio L1/L2, fallback rate, invalidation lag.
3. Thêm rate limit cho API ghi policy/role/tenant.

### Ưu tiên P2
1. Chuẩn hóa typed context thay vì `HashMap<String,String>` thuần text.
2. Thêm benchmark evaluator và translator cho AST sâu/rộng.

## 6) Security-Performance tradeoff map
```mermaid
quadrantChart
    title Security vs Performance Tradeoffs
    x-axis Low Performance Impact --> High Performance Impact
    y-axis Low Security Gain --> High Security Gain
    quadrant-1 Strategic Wins
    quadrant-2 Heavy but Worth It
    quadrant-3 Nice to Have
    quadrant-4 Fast Wins
    "AST schema validation": [0.35, 0.9]
    "gRPC TLS/mTLS": [0.65, 0.95]
    "Cache metrics + alert": [0.4, 0.7]
    "Reuse gRPC channel": [0.75, 0.35]
    "Rate limiting admin APIs": [0.45, 0.75]
```

---

## Liên kết kiến thức
- Go control plane phân tích: [02-control-plane-analysis.md](02-control-plane-analysis.md)
- Rust data plane phân tích: [03-data-plane-analysis.md](03-data-plane-analysis.md)
- Thuật ngữ bảo mật và syntax: [06-concepts-syntax-glossary.md](06-concepts-syntax-glossary.md)
