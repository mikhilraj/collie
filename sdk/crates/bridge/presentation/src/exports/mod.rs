//! Bridge presentation export modules.

/*
Purpose: Implements `cli_api` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit. State persists in the repository git common directory SQLite WAL store with zero commit pollution and zero external servers.
Exported Objects:
- `GlobalArgs`: Parsed global options stripped before subcommand dispatch.
- `parse_global_args`: Extracts global flags (`--repo`, `--pretty`) from any position before the subcommand.
- `help_text`: Returns top-level CLI usage text.
- `CliApi`: CLI facade executing parsed subcommands against a wired `CoordinatorService`.
- `parse_flag_map`: Converts CLI `--flag value` arguments into a JSON object matching the MCP tool parameter schema.
Foreign Surface: Implements `cli_api` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Dispatch Classes:
- `GlobalArgs`: Parsed global options stripped before subcommand dispatch.
- `parse_global_args`: Extracts global flags (`--repo`, `--pretty`) from any position before the subcommand.
- `help_text`: Returns top-level CLI usage text.
- `CliApi`: CLI facade executing parsed subcommands against a wired `CoordinatorService`.
- `parse_flag_map`: Converts CLI `--flag value` arguments into a JSON object matching the MCP tool parameter schema.
Contents:
- `GlobalArgs`: Parsed global options stripped before subcommand dispatch.
- `parse_global_args`: Extracts global flags (`--repo`, `--pretty`) from any position before the subcommand.
- `help_text`: Returns top-level CLI usage text.
- `CliApi`: CLI facade executing parsed subcommands against a wired `CoordinatorService`.
- `parse_flag_map`: Converts CLI `--flag value` arguments into a JSON object matching the MCP tool parameter schema.
Performance Considerations: Runs entirely in memory in time proportional to the size of its input with no external network or disk waits. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Error Handling: The `cli_api` module declaration itself carries no error path; fallible operations defined inside it return typed `CollieError` or `std::io::Error` values. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Panic Safety: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Dependencies:
- Organizes `cli_api` declarations inside the bridge presentation crate (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server) under one clean module boundary.
- Keeps `cli_api` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Related Modules:
- Organizes `cli_api` declarations inside the bridge presentation crate (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server) under one clean module boundary.
- Keeps `cli_api` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Architecture Layer: Presentation layer
Bounded Context: Bridge context
Team: Coordinator maintainers
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod cli_api;
/*
Purpose: Implements `mcp_api` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit. State persists in the repository git common directory SQLite WAL store with zero commit pollution and zero external servers.
Exported Objects:
- `McpApi`: Stdio JSON-RPC 2.0 MCP server wrapping `CoordinatorService`.
- `LineRead`: Outcome of reading a single bounded line from a `BufRead` stream.
- `read_bounded_line`: Reads at most `limit` bytes up to `\n`, draining the remainder of any oversized line safely.
- `error_response`: Builds a JSON-RPC 2.0 error envelope.
- `prop`: Builds the JSON Schema helper for a typed object property.
- `str_array_prop`: Builds a JSON Schema helper for an array of strings property.
- `object_schema`: Builds an object JSON Schema with properties and required field names.
- `schema_for_tool`: Returns the JSON input schema for one of the nine `collie_*` tools.
- `tools_list_payload`: Builds the MCP `tools/list` response payload for all nine tools.
Foreign Surface: Implements `mcp_api` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Dispatch Classes:
- `McpApi`: Stdio JSON-RPC 2.0 MCP server wrapping `CoordinatorService`.
- `LineRead`: Outcome of reading a single bounded line from a `BufRead` stream.
- `read_bounded_line`: Reads at most `limit` bytes up to `\n`, draining the remainder of any oversized line safely.
- `error_response`: Builds a JSON-RPC 2.0 error envelope.
- `prop`: Builds the JSON Schema helper for a typed object property.
- `str_array_prop`: Builds a JSON Schema helper for an array of strings property.
- `object_schema`: Builds an object JSON Schema with properties and required field names.
- `schema_for_tool`: Returns the JSON input schema for one of the nine `collie_*` tools.
- `tools_list_payload`: Builds the MCP `tools/list` response payload for all nine tools.
Contents:
- `McpApi`: Stdio JSON-RPC 2.0 MCP server wrapping `CoordinatorService`.
- `LineRead`: Outcome of reading a single bounded line from a `BufRead` stream.
- `read_bounded_line`: Reads at most `limit` bytes up to `\n`, draining the remainder of any oversized line safely.
- `error_response`: Builds a JSON-RPC 2.0 error envelope.
- `prop`: Builds the JSON Schema helper for a typed object property.
- `str_array_prop`: Builds a JSON Schema helper for an array of strings property.
- `object_schema`: Builds an object JSON Schema with properties and required field names.
- `schema_for_tool`: Returns the JSON input schema for one of the nine `collie_*` tools.
- `tools_list_payload`: Builds the MCP `tools/list` response payload for all nine tools.
Performance Considerations: Runs entirely in memory in time proportional to the size of its input with no external network or disk waits. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Error Handling: The `mcp_api` module declaration itself carries no error path; fallible operations defined inside it return typed `CollieError` or `std::io::Error` values. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Panic Safety: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Dependencies:
- Organizes `mcp_api` declarations inside the bridge presentation crate (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server) under one clean module boundary.
- Keeps `mcp_api` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Related Modules:
- Organizes `mcp_api` declarations inside the bridge presentation crate (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server) under one clean module boundary.
- Keeps `mcp_api` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Architecture Layer: Presentation layer
Bounded Context: Bridge context
Team: Coordinator maintainers
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod mcp_api;

pub use cli_api::{CliApi, GlobalArgs, help_text, parse_global_args};
pub use mcp_api::McpApi;
