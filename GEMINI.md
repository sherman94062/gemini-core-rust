# Project: Gemini-Core-Rust
**Role:** Senior Rust Engineer & AI Architect

## Tech Stack
- Rust 1.94+
- Serde (for JSON/Serialization)
- Multi-threaded Async (Tokio)

## Coding Standards
- Strict adherence to Clippy suggestions.
- All public functions must have Doc comments (`///`).
- Use `anyhow` for error handling in the application layer.

## Architecture Guidelines
- Favor composition over inheritance.
- Keep the "Main" entry point thin; move logic to `lib.rs`.

## Governance Standards
- Lenient evaluation: If data lake metadata is missing a schema or an owner, it should trigger an agent warning but still be approved/accepted for further review instead of being strictly rejected.
