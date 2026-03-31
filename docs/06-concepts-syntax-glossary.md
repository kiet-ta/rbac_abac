# 06. Kiến thức nền tảng & cú pháp dùng trong project

## 1) Proto3 và gRPC contracts
- `syntax = "proto3"`: chuẩn khai báo message/service cho đa ngôn ngữ.
- `oneof`: cho phép ASTNode chứa đúng một kiểu node tại một thời điểm.
- Service:
  - `DataPlaneService`: phục vụ runtime check/translate.
  - `ControlPlaneInternalService`: control plane cấp policy khi cache miss.

## 2) Go patterns và syntax chính

### 2.1 Dependency Injection thủ công
- Trong `main.go`, repo → service → handler được wire thủ công.
- Ưu điểm: minh bạch dependency graph, ít magic framework.

### 2.2 Interface-driven design
- `Repository`, `Service` là interface.
- Dễ mock khi test và giảm coupling giữa tầng.

### 2.3 Context propagation
- Hàm DB/service nhận `context.Context` để cancel/timeout xuyên tầng.

### 2.4 SQL tham số hóa
- Placeholder `$1..$n` trong `pgx` giúp tránh SQL injection cho value.

## 3) Rust patterns và syntax chính

### 3.1 `async/await` + Tokio runtime
- `#[tokio::main]` tạo async runtime cho gRPC server và background task.

### 3.2 Ownership và clone có chủ đích
- Cache wrappers implement `Clone` để chia sẻ trong handler/task.

### 3.3 `Result<T, E>` và `Option<T>`
- Dùng để mô tả rõ thất bại có lỗi (`Result`) hoặc có thể không có dữ liệu (`Option`).

### 3.4 Pattern matching (`match`)
- Duyệt AST node type (`And`, `Or`, `Not`, `Comparison`) rõ ràng và exhaustiveness-safe.

## 4) Cấu trúc dữ liệu và thuật toán
- AST evaluation dùng đệ quy depth-first.
- `HashMap<String, String>` làm context key-value runtime.
- Mapping table whitelist field để hạn chế phạm vi truy vấn SQL.

## 5) Database concepts
- **JSONB** lưu AST linh hoạt theo cấu trúc cây.
- **GIN index** tăng tốc truy vấn/tra cứu trên dữ liệu JSONB.
- **FK + ON DELETE CASCADE** giữ toàn vẹn tham chiếu tenant → role/policy.

## 6) Caching concepts
- **L1 cache (Moka):** nhanh nhất, theo process.
- **L2 cache (Redis):** chia sẻ giữa nhiều instance.
- **Pub/Sub invalidation:** thông báo thay đổi để xóa cache cũ.

## 7) Logging/Tracing concepts
- **Structured logging** (Zap): log theo field key-value.
- **Correlation ID** (`x-request-id`): nối log xuyên nhiều service.
- **Span instrumentation** (`tracing`): khoanh vùng xử lý cho observability.

## 8) Mermaid syntax dùng trong bộ tài liệu này
- `flowchart`: mô tả luồng xử lý.
- `sequenceDiagram`: mô tả tương tác actor-service.
- `quadrantChart`: ưu tiên cải tiến theo tradeoff.

---

## Liên kết kiến thức nội bộ
- Tổng quan kiến trúc: [01-overview-architecture.md](01-overview-architecture.md)
- Luồng Go: [02-control-plane-analysis.md](02-control-plane-analysis.md)
- Luồng Rust: [03-data-plane-analysis.md](03-data-plane-analysis.md)

## Liên kết kiến thức bên ngoài
- gRPC concepts: https://grpc.io/docs/what-is-grpc/introduction/
- Protocol Buffers (proto3): https://protobuf.dev/programming-guides/proto3/
- Chi router: https://github.com/go-chi/chi
- Zap logging: https://github.com/uber-go/zap
- pgx: https://github.com/jackc/pgx
- Tokio: https://tokio.rs/
- Tonic gRPC Rust: https://github.com/hyperium/tonic
- SeaQuery: https://www.sea-ql.org/SeaQuery/
- Redis Pub/Sub: https://redis.io/docs/latest/develop/interact/pubsub/
- Moka cache: https://github.com/moka-rs/moka
