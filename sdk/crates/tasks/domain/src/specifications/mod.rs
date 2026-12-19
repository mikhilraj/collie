//! Pure task DAG specifications.

/*
Module Title: Tasks Domain Dag Specification
Module Description: Implements `dag_specification` in the tasks module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Groups the `dag_specification` declarations inside the tasks domain crate (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Domain Responsibility:
- Organizes `dag_specification` declarations inside the tasks domain crate (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence) under one clean module boundary.
- Keeps `dag_specification` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Key Specifications:
- `validate_dependencies`: Verifies every prerequisite exists and adding `new_id -> depends_on` creates no cycle.
- `unmet_dependencies`: Returns the list of unmet prerequisite task IDs blocking `task`.
- `is_ready`: Reports whether `task` is in a claimable state and every prerequisite has landed.
Business Rules:
- Organizes `dag_specification` declarations inside the tasks domain crate (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence) under one clean module boundary.
- Keeps `dag_specification` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Composability:
- `validate_dependencies`: Verifies every prerequisite exists and adding `new_id -> depends_on` creates no cycle.
- `unmet_dependencies`: Returns the list of unmet prerequisite task IDs blocking `task`.
- `is_ready`: Reports whether `task` is in a claimable state and every prerequisite has landed.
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
pub mod dag_specification;
