//! Bridge port exports.

/*
Module Purpose: Implements `bridge_service` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge domain crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Contract Philosophy: Implements `bridge_service` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge domain crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Key Contracts:
- `EventNotifierPort`: Port for emitting best-effort notifications when `ECHO_SOCKET` is configured.
- `HostConfigPort`: Port for registering `collie mcp` inside local agent host config files.
- `DiagnosticsPort`: Port for running environment and repository diagnostics (`collie doctor`).
- `LandLockPort`: Port providing an atomic database-backed lock serializing concurrent `collie_land` operations.
Implementation Location: Implements `bridge_service` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Usage Patterns: Implements `bridge_service` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge domain crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Design Principles: Implements `bridge_service` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge domain crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Related Modules:
- Organizes `bridge_service` declarations inside the bridge domain crate (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server) under one clean module boundary.
- Keeps `bridge_service` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod bridge_service;

pub use bridge_service::{DiagnosticsPort, EventNotifierPort, HostConfigPort, LandLockPort};
