//! Lease orchestration layer.

/*
Module Title: Leases Application Services
Module Description: Implements `services` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Groups the `services` declarations inside the leases application crate (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Handlers Provided: - `services`: Submodule of the leases application crate (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Handler Naming: - `services`: Submodule of the leases application crate (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Service Dependencies: Implements `services` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Belongs to the leases application module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Online-Only Handlers: - `services`: Submodule of the leases application crate (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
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
pub mod services;
