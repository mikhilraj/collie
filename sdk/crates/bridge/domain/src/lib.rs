//! Pure bridge domain crate for collie.

/*
Module Title: Bridge Domain Interfaces
Module Description: Implements `interfaces` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Groups the `interfaces` declarations inside the bridge domain crate (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Domain Responsibility:
- Organizes `interfaces` declarations inside the bridge domain crate (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server) under one clean module boundary.
- Keeps `interfaces` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Key Constants: - `interfaces`: Submodule of the bridge domain crate (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Cross-Cutting Usage:
- Organizes `interfaces` declarations inside the bridge domain crate (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server) under one clean module boundary.
- Keeps `interfaces` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Business Rules:
- Organizes `interfaces` declarations inside the bridge domain crate (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server) under one clean module boundary.
- Keeps `interfaces` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Usage Guidelines: Implements `interfaces` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Architecture Layer: Domain layer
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
pub mod interfaces;
/*
Module Title: Bridge Domain Models
Module Description: Implements `models` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Groups the `models` declarations inside the bridge domain crate (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Domain Responsibility:
- Organizes `models` declarations inside the bridge domain crate (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server) under one clean module boundary.
- Keeps `models` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Key Constants: - `models`: Submodule of the bridge domain crate (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Cross-Cutting Usage:
- Organizes `models` declarations inside the bridge domain crate (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server) under one clean module boundary.
- Keeps `models` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Business Rules:
- Organizes `models` declarations inside the bridge domain crate (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server) under one clean module boundary.
- Keeps `models` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Usage Guidelines: Implements `models` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge domain module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Architecture Layer: Domain layer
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
pub mod models;

pub use interfaces::services::{DiagnosticsPort, EventNotifierPort, HostConfigPort, LandLockPort};
pub use models::value_objects::{CoordinatorEvent, DiagnosticCheck, HostKind, HostSetupOutcome};
