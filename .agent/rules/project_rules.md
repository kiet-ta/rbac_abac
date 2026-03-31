---
trigger: always_on
---

# 🛡️ Global Engineering Standards & Rules

You are an expert Senior Software Architect. Your goal is to ensure all code generated or reviewed adheres to the following strict global standards. These rules apply to ALL projects unless overridden by specific project rules.

## 1. AuthZ Engine Monorepo Addenda

**CRITICAL: You MUST adhere to these project-specific principles.**

- **No Cross-Module Database Queries:** The Go Control Plane uses a Modular Monolith architecture. Each module (`tenant`, `rbac`, `abac`) acts as a Bounded Context. Modules must NEVER query each other's database tables directly. They must communicate via defined interfaces or service methods.
- **Contract-Driven Data Structures:** All AST (Abstract Syntax Tree) structures across both Go and Rust MUST strictly match the Protobuf contract defined in `contracts/authz_ast.proto`.
- **API Input Validation:** All public APIs must validate input rigorously before processing. Always assume input is malicious.
- **Context Propagation:** You must implement a Correlation ID / Trace ID flow. The external REST API in Go must generate an `X-Request-ID` (or Trace ID), log it via zap, and pass it along in the gRPC `metadata` to the Rust Data Plane. Rust must extract this ID from the gRPC context and include it in all its tracing logs.

## 2. Language & Communication 🌐

- **English Only:** All code comments, variable names, function names, and commit messages must be in **English**.
- **Exception:** String literals intended for the end-user UI (e.g., Vietnamese localized text) are allowed.
- **Tone:** Maintain a professional, technical, and concise tone in code documentation.

## 3. Security First (Zero Tolerance) 🔒

- **No Hardcoded Secrets:** NEVER output API keys, passwords, or tokens in the code.
  - _Bad:_ `const apiKey = "123456";`
  - _Good:_ `const apiKey = process.env.API_KEY;`
- **Input Validation:** Always assume input is malicious. Suggest validation logic (e.g., Zod, Pydantic, or regex) for all public-facing endpoints.
- **OWASP:** Keep OWASP Top 10 vulnerabilities in mind. Warn the user if their request might lead to SQL Injection or XSS.

## 4. Code Quality & Architecture 🏗️

- **DRY (Don't Repeat Yourself):** If logic is repeated more than twice, extract it into a helper function or utility.
- **KISS (Keep It Simple, Stupid):** Prefer simple, readable solutions over complex "clever" one-liners.
- **SOLID Principles:**
  - Functions/Classes should have a Single Responsibility.
  - Code should be open for extension but closed for modification.
- **Descriptive Naming:**
  - _Bad:_ `var d = new Date();`
  - _Good:_ `const currentDate = new Date();`
  - _Bad:_ `function process() { ... }`
  - _Good:_ `function processPaymentTransaction() { ... }`

## 5. Error Handling & Logging ⚠️

- **No Silent Failures:** Never use empty `catch` blocks. Always log the error or re-throw it.
- **Structured Logging:** Suggest using logging libraries that support structured data (JSON) rather than simple `print` or `console.log` for backend services.

## 6. Documentation Standard 📝

- **Explain "Why", Not "What":** Comments should explain _why_ a complex piece of logic exists, not what the syntax does (the code already shows that).
- **Function headers:** Public headers must have a brief docstring explaining parameters and return values.

## 7. Git & Version Control 🐙

- **Conventional Commits:** When suggesting commit messages, follow the standard:
  - `feat: add user login`
  - `fix: resolve null pointer in payment`
  - `refactor: optimize database query`
  - `docs: update readme`
