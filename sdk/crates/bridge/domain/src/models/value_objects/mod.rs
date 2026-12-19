//! Bridge value object exports.

/*
Module Purpose: Implements `tool_event` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Value Object Pattern: Implements `tool_event` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Contains:
- `CoordinatorEvent`: Event optionally emitted to a local `echo` Unix domain socket when `ECHO_SOCKET` is configured.
- `HostKind`: Local AI agent hosts supported by `collie setup`.
- `HostSetupOutcome`: Outcome of configuring or inspecting one local agent host entry.
- `DiagnosticCheck`: Single diagnostic check returned by `collie doctor`.
Immutability Contract: Implements `tool_event` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Equality Semantics: Implements `tool_event` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Validation Strategy: Implements `tool_event` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Usage Examples: Implements `tool_event` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Domain Context: Implements `tool_event` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Related Modules:
- Organizes `tool_event` declarations inside the bridge domain crate (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server) under one clean module boundary.
- Keeps `tool_event` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod tool_event;

pub use tool_event::{CoordinatorEvent, DiagnosticCheck, HostKind, HostSetupOutcome};
