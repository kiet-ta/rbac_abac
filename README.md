# AuthZ Engine Monorepo

A high-performance, decoupled Authorization Engine built using a Modular Monolith **Go Control Plane** and a zero-latency **Rust Data Plane** sidecar.

## Architecture

1. **Go Control Plane**: Admin REST API (`chi`) to manage tenants, roles, and policies. It publishes changes to Redis Pub/Sub. Dual-protocol with an internal gRPC service (`ControlPlaneInternalService`) for fetching missed cache entries.
2. **Rust Data Plane**: High-performance gRPC server (`Tonic`) that evaluates `CheckPermission` queries. Caches policies using `moka` (L1) and `redis` (L2). Safely translates AST queries to dynamic SQL via `sea-query`. Subscribes to Redis for cache invalidation events.
3. **Protobuf Contracts**: Single source of truth defining `ASTNode` structures and the communication surfaces between Go and Rust.

## Technology Stack

- **Go 1.22+**: `chi` (REST), `google.golang.org/grpc`, `pgx/v5` (Neon DB connect), `golang-migrate`, `zap`, `viper`.
- **Rust 1.75+**: `tonic/prost` (gRPC), `axum` (optional metrics/health checks), `serde`, `moka`/`redis` (caching), `sea-query` (parameterized SQL building), `tokio`.
- **Database**: PostgreSQL (Neon-compatible) with JSONB AST columns + GIN Indexes. 
- **Caching/PubSub**: Redis L2 Cache + invalidation listener channel.

## Directory Structure

- `contracts/`: Single source of truth gRPC Protobuf definition (`authz_ast.proto`).
- `control-plane/`: The Go API managing persistent logic.
- `data-plane/`: The Rust sidecar managing real-time validations.
- `.agent/rules/`: Enforced rules (Correlation ID passing, Secure Coding, No cross-module querying).
- `.gitignore` & `.env.example`: Monorepo root configuration points.
# rbac_abac
