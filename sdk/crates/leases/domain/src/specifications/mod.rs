//! Pure glob and path-overlap specifications.

/*
Module Title: Leases Domain Glob Specification
Module Description: Implements `glob_specification` in the leases module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Groups the `glob_specification` declarations inside the leases domain crate (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Domain Responsibility:
- Organizes `glob_specification` declarations inside the leases domain crate (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing) under one clean module boundary.
- Keeps `glob_specification` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Key Specifications:
- `normalize_pattern`: Normalizes a repository-relative path or glob pattern and rejects traversal or `.git` targets.
- `segments_overlap`: Reports whether two single path segments (supporting `*` and `?`) can match a common segment.
- `glob_matches`: Reports whether a normalized pattern matches a concrete normalized path (including directory prefix).
- `patterns_overlap`: Reports whether two normalized paths or globs can match a common file or subtree.
- `seg_lists_overlap`: Dynamic-programming intersection check over two segment lists with `**` wildcards.
- `modes_conflict`: Reports whether two lease modes conflict when held by different agents over overlapping paths.
Business Rules:
- Organizes `glob_specification` declarations inside the leases domain crate (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing) under one clean module boundary.
- Keeps `glob_specification` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Composability:
- `normalize_pattern`: Normalizes a repository-relative path or glob pattern and rejects traversal or `.git` targets.
- `segments_overlap`: Reports whether two single path segments (supporting `*` and `?`) can match a common segment.
- `glob_matches`: Reports whether a normalized pattern matches a concrete normalized path (including directory prefix).
- `patterns_overlap`: Reports whether two normalized paths or globs can match a common file or subtree.
- `seg_lists_overlap`: Dynamic-programming intersection check over two segment lists with `**` wildcards.
- `modes_conflict`: Reports whether two lease modes conflict when held by different agents over overlapping paths.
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
pub mod glob_specification;
