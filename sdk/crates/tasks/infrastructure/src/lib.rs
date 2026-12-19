//! Task infrastructure crate implementing SQLite WAL persistence.

/*
Purpose: Implements `repositories` in the tasks module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Belongs to the tasks infrastructure module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks infrastructure crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
Actors: - `repositories`: Submodule of the tasks infrastructure crate (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Message Types: - `repositories`: Submodule of the tasks infrastructure crate (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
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

pub use repositories::SqliteTaskRepository;
