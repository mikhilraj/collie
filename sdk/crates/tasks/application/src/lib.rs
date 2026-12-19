//! Task DAG application crate for collie.

/*
Module Title: Tasks Application Orchestration
Module Description: Implements `orchestration` in the tasks module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Groups the `orchestration` declarations inside the tasks application crate (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Application Responsibility: - `orchestration`: Submodule of the tasks application crate (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Key Constants: - `orchestration`: Submodule of the tasks application crate (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Cross-Cutting Usage:
- Organizes `orchestration` declarations inside the tasks application crate (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence) under one clean module boundary.
- Keeps `orchestration` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Workflow Requirements: - `orchestration`: Submodule of the tasks application crate (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Usage Guidelines: Implements `orchestration` in the tasks module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Architecture Layer: Application layer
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
pub mod orchestration;

pub use orchestration::services::{CreateTaskInput, HandoffTaskInput, TaskApplicationService};
