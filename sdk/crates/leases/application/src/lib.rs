//! Lease and leadership application crate for collie.

/*
Module Title: Leases Application Orchestration
Module Description: Implements `orchestration` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Groups the `orchestration` declarations inside the leases application crate (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Application Responsibility: - `orchestration`: Submodule of the leases application crate (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Key Constants: - `orchestration`: Submodule of the leases application crate (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Cross-Cutting Usage:
- Organizes `orchestration` declarations inside the leases application crate (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing) under one clean module boundary.
- Keeps `orchestration` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Workflow Requirements: - `orchestration`: Submodule of the leases application crate (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Usage Guidelines: Implements `orchestration` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Architecture Layer: Application layer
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
pub mod orchestration;

pub use orchestration::services::{
    LeadApplicationService, LeadCommand, LeaseApplicationService, validate_ttl,
};
