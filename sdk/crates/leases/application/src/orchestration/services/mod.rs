//! Lease and leadership application service exports.

/*
Module Title: Leases Application Lease Application Service
Module Description: Implements `lease_application_service` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Groups the `lease_application_service` declarations inside the leases application crate (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
Use Cases Provided:
- `validate_ttl`: Clamps and validates a requested TTL duration in seconds.
- `LeaseApplicationService`: Application service orchestrating TTL path/glob leases.
- `LeadCommand`: Input command for `LeadApplicationService::execute`.
- `LeadApplicationService`: Application service managing lease-backed leadership with monotonic `lead_epoch` fencing.
Facade Companion: Implements `lease_application_service` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Domain Coordination: Implements `lease_application_service` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Infrastructure Orchestration:
- `validate_ttl`: Clamps and validates a requested TTL duration in seconds.
- `LeaseApplicationService`: Application service orchestrating TTL path/glob leases.
- `LeadCommand`: Input command for `LeadApplicationService::execute`.
- `LeadApplicationService`: Application service managing lease-backed leadership with monotonic `lead_epoch` fencing.
Transaction Management: `lease_application_service` does not open a database transaction directly. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
Error Handling Strategy: Implements `lease_application_service` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Input/Output Transformation: Implements `lease_application_service` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
Performance Characteristics: Runs entirely in memory in time proportional to the size of its input with no external network or disk waits. Part of the leases application crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
Architecture Layer: Application layer
Bounded Context: Leases context
Team: Coordinator maintainers
Related Modules:
- Organizes `lease_application_service` declarations inside the leases application crate (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing) under one clean module boundary.
- Keeps `lease_application_service` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod lease_application_service;

pub use lease_application_service::{
    LeadApplicationService, LeadCommand, LeaseApplicationService, validate_ttl,
};
