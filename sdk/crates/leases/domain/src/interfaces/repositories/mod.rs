//! Lease and leadership repository port exports.

/*
Module Purpose: Implements `lease_repository` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
Contract Philosophy: Implements `lease_repository` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
Key Contracts:
- `LeaseRepository`: Persistence port for path/glob TTL leases.
- `LeadRepository`: Persistence port for lease-backed leadership and monotonic `lead_epoch` fencing.
Implementation Location: Implements `lease_repository` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Usage Patterns: Implements `lease_repository` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
Design Principles: Implements `lease_repository` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
Related Modules:
- Organizes `lease_repository` declarations inside the leases domain crate (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing) under one clean module boundary.
- Keeps `lease_repository` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod lease_repository;

pub use lease_repository::{LeadRepository, LeaseRepository};
