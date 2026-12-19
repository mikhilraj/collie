//! Lease and leadership entity exports.

/*
Module Title: Leases Domain Lease
Module Description: Implements `lease` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Groups the `lease` declarations inside the leases domain crate (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Domain Responsibility:
- Organizes `lease` declarations inside the leases domain crate (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing) under one clean module boundary.
- Keeps `lease` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Key Entities:
- `Lease`: An active or expired path/glob TTL lease held by an agent.
- `LeaseConflict`: Describes a collision between a requested path/glob lease and an active lease.
- `LeadState`: Coordination mode and lease-backed leadership state with monotonic `lead_epoch` fencing.
Belongs To Aggregate: Implements `lease` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Business Rules:
- Organizes `lease` declarations inside the leases domain crate (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing) under one clean module boundary.
- Keeps `lease` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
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
pub mod lease;

pub use lease::{LeadState, Lease, LeaseConflict};
