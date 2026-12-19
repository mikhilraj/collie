//! Bridge domain models.

/*
Module Title: Bridge Domain Value Objects
Module Description: Implements `value_objects` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Groups the `value_objects` declarations inside the bridge domain crate (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Domain Responsibility:
- Organizes `value_objects` declarations inside the bridge domain crate (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server) under one clean module boundary.
- Keeps `value_objects` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Key Aggregates: - `value_objects`: Submodule of the bridge domain crate (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Business Rules:
- Organizes `value_objects` declarations inside the bridge domain crate (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server) under one clean module boundary.
- Keeps `value_objects` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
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
pub mod value_objects;
