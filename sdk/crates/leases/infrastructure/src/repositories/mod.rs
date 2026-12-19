//! SQLite lease and leadership repository exports.

/*
Purpose: Implements `sqlite_lease_repository` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases infrastructure crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
Database Technology: Implements `sqlite_lease_repository` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Belongs to the leases infrastructure module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Implements:
- `open_db`: Opens a WAL-configured SQLite connection with a 5-second busy timeout.
- `lease_id_for`: Derives a deterministic unique lease id for `(agent, pattern)`.
- `query_active_leases`: Loads all active leases (`expires_ms > now_ms`) inside an existing connection or transaction.
- `SqliteLeaseRepository`: SQLite-backed TTL path/glob lease repository.
- `SqliteLeadRepository`: SQLite-backed leadership fencing repository storing monotonic `lead_epoch` in singleton row `id = 1`.
Data Mapping: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`.
Contents:
- `open_db`: Opens a WAL-configured SQLite connection with a 5-second busy timeout.
- `lease_id_for`: Derives a deterministic unique lease id for `(agent, pattern)`.
- `query_active_leases`: Loads all active leases (`expires_ms > now_ms`) inside an existing connection or transaction.
- `SqliteLeaseRepository`: SQLite-backed TTL path/glob lease repository.
- `SqliteLeadRepository`: SQLite-backed leadership fencing repository storing monotonic `lead_epoch` in singleton row `id = 1`.
Performance Considerations:
- `open_db`: Opens a WAL-configured SQLite connection with a 5-second busy timeout.
- `lease_id_for`: Derives a deterministic unique lease id for `(agent, pattern)`.
- `query_active_leases`: Loads all active leases (`expires_ms > now_ms`) inside an existing connection or transaction.
- `SqliteLeaseRepository`: SQLite-backed TTL path/glob lease repository.
- `SqliteLeadRepository`: SQLite-backed leadership fencing repository storing monotonic `lead_epoch` in singleton row `id = 1`.
Error Handling: The `sqlite_lease_repository` module declaration itself carries no error path; fallible operations defined inside it return typed `CollieError` or `std::io::Error` values.
Transaction Management: Repository implementations inside this module use SQLite WAL connections with `BEGIN IMMEDIATE` write transactions for multi-step mutations.
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
Dependencies:
- Organizes `sqlite_lease_repository` declarations inside the leases infrastructure crate (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing) under one clean module boundary.
- Keeps `sqlite_lease_repository` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Related Modules:
- Organizes `sqlite_lease_repository` declarations inside the leases infrastructure crate (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing) under one clean module boundary.
- Keeps `sqlite_lease_repository` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod sqlite_lease_repository;

pub use sqlite_lease_repository::{SqliteLeadRepository, SqliteLeaseRepository};
