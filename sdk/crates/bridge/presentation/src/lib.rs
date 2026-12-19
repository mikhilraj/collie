//! Bridge presentation crate exposing the CLI and bounded stdio MCP server.

/*
Purpose: Implements `exports` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
Crate: Implements `exports` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Symbols: - `exports`: Submodule of the bridge presentation crate (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
ABI Sections: - `exports`: Submodule of the bridge presentation crate (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Handle Parameter: Implements `exports` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Status Type: Implements `exports` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Buffers: - `exports`: Submodule of the bridge presentation crate (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Callbacks: Implements `exports` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Error Detail: Implements `exports` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Panic Safety: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Dependencies:
- Organizes `exports` declarations inside the bridge presentation crate (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server) under one clean module boundary.
- Keeps `exports` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod exports;

pub use exports::{CliApi, GlobalArgs, McpApi, help_text, parse_global_args};
