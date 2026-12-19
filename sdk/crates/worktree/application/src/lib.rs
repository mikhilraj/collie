//! Worktree application crate for collie.

/*
Module Title: Worktree Application Orchestration
Module Description: Implements `orchestration` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Groups the `orchestration` declarations inside the worktree application crate (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Application Responsibility: - `orchestration`: Submodule of the worktree application crate (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Key Constants: - `orchestration`: Submodule of the worktree application crate (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Cross-Cutting Usage:
- Organizes `orchestration` declarations inside the worktree application crate (isolated Git worktree lifecycle and in-memory git merge-tree preflight) under one clean module boundary.
- Keeps `orchestration` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Workflow Requirements: - `orchestration`: Submodule of the worktree application crate (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Usage Guidelines: Implements `orchestration` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree application module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Architecture Layer: Application layer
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
pub mod orchestration;

pub use orchestration::services::WorktreeApplicationService;
