//! Task application service exports.

/*
Module Title: Tasks Application Task Application Service
Module Description: Implements `task_application_service` in the tasks module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Groups the `task_application_service` declarations inside the tasks application crate (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Use Cases Provided:
- `CreateTaskInput`: Input parameters for creating a task node.
- `HandoffTaskInput`: Input parameters for handing off or checkpointing a task.
- `TaskApplicationService`: Application service orchestrating task DAG operations over `TaskRepository`.
Facade Companion: Implements `task_application_service` in the tasks module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Domain Coordination: Implements `task_application_service` in the tasks module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Infrastructure Orchestration:
- `CreateTaskInput`: Input parameters for creating a task node.
- `HandoffTaskInput`: Input parameters for handing off or checkpointing a task.
- `TaskApplicationService`: Application service orchestrating task DAG operations over `TaskRepository`.
Transaction Management: `task_application_service` does not open a database transaction directly. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
Error Handling Strategy: Implements `task_application_service` in the tasks module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Input/Output Transformation: Implements `task_application_service` in the tasks module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
Performance Characteristics: Runs entirely in memory in time proportional to the size of its input with no external network or disk waits. Part of the tasks application crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
Architecture Layer: Application layer
Bounded Context: Tasks context
Team: Coordinator maintainers
Related Modules:
- Organizes `task_application_service` declarations inside the tasks application crate (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence) under one clean module boundary.
- Keeps `task_application_service` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod task_application_service;

pub use task_application_service::{CreateTaskInput, HandoffTaskInput, TaskApplicationService};
