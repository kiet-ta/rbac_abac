# Tài liệu kỹ thuật AuthZ Engine

## Mục tiêu tài liệu
Bộ tài liệu này phân tích chi tiết toàn bộ source code hiện tại của monorepo, gồm:
- Luồng xử lý end-to-end (flowchart + sequence diagram).
- Điểm kiểm soát security và performance theo từng module.
- Phân tích theo từng file để onboarding nhanh.
- Giải thích khái niệm, cú pháp, và pattern đang dùng trong dự án.

## Cách đọc theo lộ trình
1. Bắt đầu từ [01-overview-architecture.md](01-overview-architecture.md).
2. Đi sâu vào Go control plane ở [02-control-plane-analysis.md](02-control-plane-analysis.md).
3. Đi sâu vào Rust data plane ở [03-data-plane-analysis.md](03-data-plane-analysis.md).
4. Đọc bản đồ file đầy đủ tại [04-file-by-file-map.md](04-file-by-file-map.md).
5. Đọc checklist security/performance tại [05-security-performance-review.md](05-security-performance-review.md).
6. Tra cứu khái niệm và syntax tại [06-concepts-syntax-glossary.md](06-concepts-syntax-glossary.md).
7. Xem value thực tế qua sequence tại [07-sequence-and-practical-value.md](07-sequence-and-practical-value.md).
8. Theo dõi roadmap triển khai nhánh improve tại [08-improve-implementation-roadmap.md](08-improve-implementation-roadmap.md).
9. Xem báo cáo delta chi tiết field/function/flow tại [09-improve-branch-delta-report.md](09-improve-branch-delta-report.md).

## Sơ đồ điều hướng tài liệu
```mermaid
flowchart TD
    A[Start: New Engineer] --> B[01 Overview & Architecture]
    B --> C[02 Control Plane Analysis]
    B --> D[03 Data Plane Analysis]
    C --> E[04 File-by-file Map]
    D --> E
    E --> F[05 Security & Performance Review]
    F --> G[06 Concepts & Syntax Glossary]
    G --> H[07 Sequence & Practical Value]
    H --> I[08 Improve Roadmap]
    I --> J[09 Detailed Delta Report]
```

## Quy tắc phân tích đã áp dụng
- `deep-review`: rà soát chất lượng, security, và rủi ro vận hành.
- `explain-architect`: giải thích kiến trúc theo góc nhìn onboarding.
- `docs-write`: trình bày tài liệu rõ ràng, có thể đọc độc lập từng phần.
- `mermaidjs-v11`: trực quan hóa luồng bằng sơ đồ Mermaid.
- `ENGINEERING_STANDARD`: nhấn mạnh secure coding, logging, DRY/KISS, và xử lý lỗi có chủ đích.
