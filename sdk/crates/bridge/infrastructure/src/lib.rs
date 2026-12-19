//! Bridge infrastructure crate implementing SQLite bootstrap, land lock, host setup, and echo notifications.

/*
Purpose: Implements `adapters` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge infrastructure crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
Actors: - `adapters`: Submodule of the bridge infrastructure crate (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Message Types: - `adapters`: Submodule of the bridge infrastructure crate (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod adapters;
/*
Purpose: Implements `repositories` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge infrastructure crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
Actors: - `repositories`: Submodule of the bridge infrastructure crate (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Message Types: - `repositories`: Submodule of the bridge infrastructure crate (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod repositories;

pub use adapters::{EchoNotifierAdapter, HostSetupAdapter};
pub use repositories::SqliteStore;
