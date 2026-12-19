//! Task orchestration layer.

/*
Module Title: Tasks Application Services
Module Description: Implements `services` in the tasks module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Groups the `services` declarations inside the tasks application crate (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Handlers Provided: - `services`: Submodule of the tasks application crate (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Handler Naming: - `services`: Submodule of the tasks application crate (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Service Dependencies: Implements `services` in the tasks module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Belongs to the tasks application module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Online-Only Handlers: - `services`: Submodule of the tasks application crate (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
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
pub mod services;
