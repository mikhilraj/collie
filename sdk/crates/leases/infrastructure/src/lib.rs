//! Lease and leadership infrastructure crate implementing SQLite WAL persistence.

/*
Purpose: Implements `repositories` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases infrastructure crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
Actors: - `repositories`: Submodule of the leases infrastructure crate (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Message Types: - `repositories`: Submodule of the leases infrastructure crate (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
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

pub use repositories::{SqliteLeadRepository, SqliteLeaseRepository};
