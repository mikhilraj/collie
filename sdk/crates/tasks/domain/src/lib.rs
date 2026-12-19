//! Pure task DAG domain crate for collie.

/*
Module Title: Tasks Domain Interfaces
Module Description: Implements `interfaces` in the tasks module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Groups the `interfaces` declarations inside the tasks domain crate (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Domain Responsibility:
- Organizes `interfaces` declarations inside the tasks domain crate (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence) under one clean module boundary.
- Keeps `interfaces` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Key Constants: - `interfaces`: Submodule of the tasks domain crate (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Cross-Cutting Usage:
- Organizes `interfaces` declarations inside the tasks domain crate (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence) under one clean module boundary.
- Keeps `interfaces` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Business Rules:
- Organizes `interfaces` declarations inside the tasks domain crate (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence) under one clean module boundary.
- Keeps `interfaces` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Usage Guidelines: Implements `interfaces` in the tasks module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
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
pub mod interfaces;
/*
Module Title: Tasks Domain Models
Module Description: Implements `models` in the tasks module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Groups the `models` declarations inside the tasks domain crate (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Domain Responsibility:
- Organizes `models` declarations inside the tasks domain crate (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence) under one clean module boundary.
- Keeps `models` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Key Constants: - `models`: Submodule of the tasks domain crate (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Cross-Cutting Usage:
- Organizes `models` declarations inside the tasks domain crate (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence) under one clean module boundary.
- Keeps `models` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Business Rules:
- Organizes `models` declarations inside the tasks domain crate (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence) under one clean module boundary.
- Keeps `models` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Usage Guidelines: Implements `models` in the tasks module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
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
pub mod models;
/*
Module Title: Tasks Domain Specifications
Module Description: Implements `specifications` in the tasks module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Groups the `specifications` declarations inside the tasks domain crate (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Domain Responsibility:
- Organizes `specifications` declarations inside the tasks domain crate (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence) under one clean module boundary.
- Keeps `specifications` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Key Constants: - `specifications`: Submodule of the tasks domain crate (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Cross-Cutting Usage:
- Organizes `specifications` declarations inside the tasks domain crate (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence) under one clean module boundary.
- Keeps `specifications` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Business Rules:
- Organizes `specifications` declarations inside the tasks domain crate (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence) under one clean module boundary.
- Keeps `specifications` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Usage Guidelines: Implements `specifications` in the tasks module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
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
pub mod specifications;

pub use interfaces::repositories::TaskRepository;
pub use models::entities::{EvidenceReceipt, Task};
pub use specifications::dag_specification::{is_ready, unmet_dependencies, validate_dependencies};
