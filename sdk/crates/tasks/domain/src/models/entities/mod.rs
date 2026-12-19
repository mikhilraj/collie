//! Task entity exports.

/*
Module Title: Tasks Domain Task
Module Description: Implements `task` in the tasks module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Groups the `task` declarations inside the tasks domain crate (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Domain Responsibility:
- Organizes `task` declarations inside the tasks domain crate (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence) under one clean module boundary.
- Keeps `task` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Key Entities:
- `EvidenceReceipt`: Verification receipt required before landing a task branch into base.
- `Task`: Task node tracked in the dependency-aware coordinator DAG.
Belongs To Aggregate: Implements `task` in the tasks module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Business Rules:
- Organizes `task` declarations inside the tasks domain crate (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence) under one clean module boundary.
- Keeps `task` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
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
pub mod task;

pub use task::{EvidenceReceipt, Task};
