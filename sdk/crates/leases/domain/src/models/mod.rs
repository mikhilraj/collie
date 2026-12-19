//! Lease domain models.

/*
Module Title: Leases Domain Entities
Module Description: Implements `entities` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Groups the `entities` declarations inside the leases domain crate (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Domain Responsibility:
- Organizes `entities` declarations inside the leases domain crate (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing) under one clean module boundary.
- Keeps `entities` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Key Aggregates: - `entities`: Submodule of the leases domain crate (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Business Rules:
- Organizes `entities` declarations inside the leases domain crate (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing) under one clean module boundary.
- Keeps `entities` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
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
pub mod entities;
