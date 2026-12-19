//! SQLite task repository exports.

/*
Purpose: Implements `sqlite_task_repository` in the tasks module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Belongs to the tasks infrastructure module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks infrastructure crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
Database Technology: Implements `sqlite_task_repository` in the tasks module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Belongs to the tasks infrastructure module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Implements:
- `SqliteTaskRepository`: SQLite-backed task DAG repository with atomic `BEGIN IMMEDIATE` claim transactions.
- `RawTaskRow`: Implements `RawTaskRow` in the tasks module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
- `load_deps`: Loads all prerequisite task IDs for `task_id`.
- `decode_task`: Decodes a raw SQLite row and its dependency IDs into a `Task`.
- `encode_string_array`: Encodes a slice of strings as a compact JSON array.
- `decode_string_array`: Decodes a JSON string array from SQLite storage.
- `decode_receipt`: Decodes an `EvidenceReceipt` stored as JSON in SQLite.
Data Mapping: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`.
Contents:
- `SqliteTaskRepository`: SQLite-backed task DAG repository with atomic `BEGIN IMMEDIATE` claim transactions.
- `RawTaskRow`: Implements `RawTaskRow` in the tasks module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
- `load_deps`: Loads all prerequisite task IDs for `task_id`.
- `decode_task`: Decodes a raw SQLite row and its dependency IDs into a `Task`.
- `encode_string_array`: Encodes a slice of strings as a compact JSON array.
- `decode_string_array`: Decodes a JSON string array from SQLite storage.
- `decode_receipt`: Decodes an `EvidenceReceipt` stored as JSON in SQLite.
Performance Considerations:
- `SqliteTaskRepository`: SQLite-backed task DAG repository with atomic `BEGIN IMMEDIATE` claim transactions.
- `RawTaskRow`: Implements `RawTaskRow` in the tasks module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
- `load_deps`: Loads all prerequisite task IDs for `task_id`.
- `decode_task`: Decodes a raw SQLite row and its dependency IDs into a `Task`.
- `encode_string_array`: Encodes a slice of strings as a compact JSON array.
- `decode_string_array`: Decodes a JSON string array from SQLite storage.
- `decode_receipt`: Decodes an `EvidenceReceipt` stored as JSON in SQLite.
Error Handling: The `sqlite_task_repository` module declaration itself carries no error path; fallible operations defined inside it return typed `CollieError` or `std::io::Error` values.
Transaction Management: Repository implementations inside this module use SQLite WAL connections with `BEGIN IMMEDIATE` write transactions for multi-step mutations.
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
Dependencies:
- Organizes `sqlite_task_repository` declarations inside the tasks infrastructure crate (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence) under one clean module boundary.
- Keeps `sqlite_task_repository` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Related Modules:
- Organizes `sqlite_task_repository` declarations inside the tasks infrastructure crate (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence) under one clean module boundary.
- Keeps `sqlite_task_repository` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod sqlite_task_repository;

pub use sqlite_task_repository::SqliteTaskRepository;
