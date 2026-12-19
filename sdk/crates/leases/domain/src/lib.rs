//! Pure TTL lease and leadership fencing domain crate for collie.

/*
Module Title: Leases Domain Interfaces
Module Description: Implements `interfaces` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Groups the `interfaces` declarations inside the leases domain crate (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Domain Responsibility:
- Organizes `interfaces` declarations inside the leases domain crate (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing) under one clean module boundary.
- Keeps `interfaces` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Key Constants: - `interfaces`: Submodule of the leases domain crate (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Cross-Cutting Usage:
- Organizes `interfaces` declarations inside the leases domain crate (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing) under one clean module boundary.
- Keeps `interfaces` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Business Rules:
- Organizes `interfaces` declarations inside the leases domain crate (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing) under one clean module boundary.
- Keeps `interfaces` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Usage Guidelines: Implements `interfaces` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Architecture Layer: Domain layer
Bounded Context: Leases context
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
Module Title: Leases Domain Models
Module Description: Implements `models` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Groups the `models` declarations inside the leases domain crate (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Domain Responsibility:
- Organizes `models` declarations inside the leases domain crate (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing) under one clean module boundary.
- Keeps `models` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Key Constants: - `models`: Submodule of the leases domain crate (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Cross-Cutting Usage:
- Organizes `models` declarations inside the leases domain crate (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing) under one clean module boundary.
- Keeps `models` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Business Rules:
- Organizes `models` declarations inside the leases domain crate (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing) under one clean module boundary.
- Keeps `models` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Usage Guidelines: Implements `models` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Architecture Layer: Domain layer
Bounded Context: Leases context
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
Module Title: Leases Domain Specifications
Module Description: Implements `specifications` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Groups the `specifications` declarations inside the leases domain crate (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Domain Responsibility:
- Organizes `specifications` declarations inside the leases domain crate (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing) under one clean module boundary.
- Keeps `specifications` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Key Constants: - `specifications`: Submodule of the leases domain crate (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Cross-Cutting Usage:
- Organizes `specifications` declarations inside the leases domain crate (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing) under one clean module boundary.
- Keeps `specifications` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Business Rules:
- Organizes `specifications` declarations inside the leases domain crate (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing) under one clean module boundary.
- Keeps `specifications` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Usage Guidelines: Implements `specifications` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Architecture Layer: Domain layer
Bounded Context: Leases context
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

pub use interfaces::repositories::{LeadRepository, LeaseRepository};
pub use models::entities::{LeadState, Lease, LeaseConflict};
pub use specifications::glob_specification::{
    glob_matches, modes_conflict, normalize_pattern, patterns_overlap,
};
