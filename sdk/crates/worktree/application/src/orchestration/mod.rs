//! Worktree orchestration layer.

/*
Module Title: Worktree Application Services
Module Description: Implements `services` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Groups the `services` declarations inside the worktree application crate (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Handlers Provided: - `services`: Submodule of the worktree application crate (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Handler Naming: - `services`: Submodule of the worktree application crate (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Service Dependencies: Implements `services` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree application module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Online-Only Handlers: - `services`: Submodule of the worktree application crate (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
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
pub mod services;
