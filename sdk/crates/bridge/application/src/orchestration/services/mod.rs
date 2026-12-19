//! Coordinator application service exports.

/*
Module Title: Bridge Application Coordinator Application Service
Module Description: Implements `coordinator_application_service` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Groups the `coordinator_application_service` declarations inside the bridge application crate (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Use Cases Provided:
- `CoordinatorParts`: All ports and application services wired into `CoordinatorService`.
- `CoordinatorService`: Top-level application facade executing the nine `collie_*` tools plus `setup` and `doctor`.
Facade Companion: Implements `coordinator_application_service` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Domain Coordination: Implements `coordinator_application_service` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Infrastructure Orchestration:
- `CoordinatorParts`: All ports and application services wired into `CoordinatorService`.
- `CoordinatorService`: Top-level application facade executing the nine `collie_*` tools plus `setup` and `doctor`.
Transaction Management: `coordinator_application_service` does not open a database transaction directly. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Error Handling Strategy: Implements `coordinator_application_service` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Input/Output Transformation: Implements `coordinator_application_service` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Performance Characteristics: Runs entirely in memory in time proportional to the size of its input with no external network or disk waits. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Architecture Layer: Application layer
Bounded Context: Bridge context
Team: Coordinator maintainers
Related Modules:
- Organizes `coordinator_application_service` declarations inside the bridge application crate (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server) under one clean module boundary.
- Keeps `coordinator_application_service` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod coordinator_application_service;

pub use coordinator_application_service::{CoordinatorParts, CoordinatorService};
