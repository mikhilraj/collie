//! Bridge application crate orchestrating all nine collie tools, setup, and doctor.

/*
Module Title: Bridge Application Orchestration
Module Description: Implements `orchestration` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Groups the `orchestration` declarations inside the bridge application crate (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Application Responsibility: - `orchestration`: Submodule of the bridge application crate (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Key Constants: - `orchestration`: Submodule of the bridge application crate (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Cross-Cutting Usage:
- Organizes `orchestration` declarations inside the bridge application crate (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server) under one clean module boundary.
- Keeps `orchestration` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Workflow Requirements: - `orchestration`: Submodule of the bridge application crate (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Usage Guidelines: Implements `orchestration` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Architecture Layer: Application layer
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
pub mod orchestration;
/*
Module Title: Bridge Application Transformation
Module Description: Implements `transformation` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Groups the `transformation` declarations inside the bridge application crate (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Application Responsibility: - `transformation`: Submodule of the bridge application crate (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Key Constants: - `transformation`: Submodule of the bridge application crate (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Cross-Cutting Usage:
- Organizes `transformation` declarations inside the bridge application crate (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server) under one clean module boundary.
- Keeps `transformation` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Workflow Requirements: - `transformation`: Submodule of the bridge application crate (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Usage Guidelines: Implements `transformation` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Architecture Layer: Application layer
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
pub mod transformation;

pub use orchestration::services::{CoordinatorParts, CoordinatorService};
