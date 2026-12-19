//! Task domain models.

/*
Module Title: Tasks Domain Entities
Module Description: Implements `entities` in the tasks module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Groups the `entities` declarations inside the tasks domain crate (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Domain Responsibility:
- Organizes `entities` declarations inside the tasks domain crate (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence) under one clean module boundary.
- Keeps `entities` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Key Aggregates: - `entities`: Submodule of the tasks domain crate (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Business Rules:
- Organizes `entities` declarations inside the tasks domain crate (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence) under one clean module boundary.
- Keeps `entities` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Architecture Layer: Domain layer
Bounded Context: Tasks context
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
pub mod entities;
