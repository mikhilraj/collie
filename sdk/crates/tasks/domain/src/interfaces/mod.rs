//! Task domain port interfaces.

/*
Module Purpose: Implements `repositories` in the tasks module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks domain crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
Contract Philosophy: Implements `repositories` in the tasks module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks domain crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
Key Contracts: - `repositories`: Submodule of the tasks domain crate (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Implementation Location: Implements `repositories` in the tasks module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Usage Patterns: Implements `repositories` in the tasks module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks domain crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
Design Principles: Implements `repositories` in the tasks module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks domain crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
Related Modules:
- Organizes `repositories` declarations inside the tasks domain crate (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence) under one clean module boundary.
- Keeps `repositories` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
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
