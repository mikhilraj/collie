//! Worktree domain models.

/*
Module Title: Worktree Domain Value Objects
Module Description: Implements `value_objects` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Groups the `value_objects` declarations inside the worktree domain crate (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Domain Responsibility:
- Organizes `value_objects` declarations inside the worktree domain crate (isolated Git worktree lifecycle and in-memory git merge-tree preflight) under one clean module boundary.
- Keeps `value_objects` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Key Aggregates: - `value_objects`: Submodule of the worktree domain crate (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Business Rules:
- Organizes `value_objects` declarations inside the worktree domain crate (isolated Git worktree lifecycle and in-memory git merge-tree preflight) under one clean module boundary.
- Keeps `value_objects` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Architecture Layer: Domain layer
Bounded Context: Worktree context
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
pub mod value_objects;
