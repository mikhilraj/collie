//! SQLite coordinator store exports.

/*
Purpose: Implements `sqlite_store_repository` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge infrastructure crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
Database Technology: Implements `sqlite_store_repository` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Implements:
- `SqliteStore`: SQLite coordinator store responsible for schema bootstrap and serialized `land_lock` acquisition.
- `ensure_private_dir`: Ensures `dir` exists and restricts permissions to `0700` on Unix systems.
Data Mapping: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`.
Contents:
- `SqliteStore`: SQLite coordinator store responsible for schema bootstrap and serialized `land_lock` acquisition.
- `ensure_private_dir`: Ensures `dir` exists and restricts permissions to `0700` on Unix systems.
Performance Considerations:
- `SqliteStore`: SQLite coordinator store responsible for schema bootstrap and serialized `land_lock` acquisition.
- `ensure_private_dir`: Ensures `dir` exists and restricts permissions to `0700` on Unix systems.
Error Handling: The `sqlite_store_repository` module declaration itself carries no error path; fallible operations defined inside it return typed `CollieError` or `std::io::Error` values.
Transaction Management: Repository implementations inside this module use SQLite WAL connections with `BEGIN IMMEDIATE` write transactions for multi-step mutations.
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
Dependencies:
- Organizes `sqlite_store_repository` declarations inside the bridge infrastructure crate (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server) under one clean module boundary.
- Keeps `sqlite_store_repository` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Related Modules:
- Organizes `sqlite_store_repository` declarations inside the bridge infrastructure crate (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server) under one clean module boundary.
- Keeps `sqlite_store_repository` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod sqlite_store_repository;

pub use sqlite_store_repository::SqliteStore;
