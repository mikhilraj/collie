# Contributing to Collie

Thank you for contributing to **Collie**.

## Local Development

Collie consists of two Rust workspaces (`contracts/` and `sdk/`):

```bash
(cd contracts && cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace)
(cd sdk && cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace)
```

## Guidelines

- Keep `contracts/` and all `domain`, `application`, and `presentation` crates pure Rust standard library with zero external dependencies.
- Never use `unsafe`, `.unwrap()`, `.expect()`, or `panic!()` in non-test code (enforced at compile time via workspace lints).
- Use Conventional Commits (`feat:`, `fix:`, `docs:`, `refactor:`, `test:`, `chore:`) with headers <= 72 characters.
- All contributions are licensed under the Apache License, Version 2.0 (with `NOTICE`).
