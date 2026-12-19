//! Worktree application service exports.

/*
Module Title: Worktree Application Worktree Application Service
Module Description: Implements `worktree_application_service` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Groups the `worktree_application_service` declarations inside the worktree application crate (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
Use Cases Provided:
- `WorktreeApplicationService`: Application service coordinating Git worktrees over `WorktreePort`.
- `validate_branch_name`: Validates a Git branch name to prevent flag injection (`-`) and invalid ref syntax.
Facade Companion: Implements `worktree_application_service` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree application module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Domain Coordination: Implements `worktree_application_service` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree application module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Infrastructure Orchestration:
- `WorktreeApplicationService`: Application service coordinating Git worktrees over `WorktreePort`.
- `validate_branch_name`: Validates a Git branch name to prevent flag injection (`-`) and invalid ref syntax.
Transaction Management: `worktree_application_service` does not open a database transaction directly. Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
Error Handling Strategy: Implements `worktree_application_service` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree application module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Input/Output Transformation: Implements `worktree_application_service` in the worktree module (isolated Git worktree lifecycle and in-memory git merge-tree preflight). Belongs to the worktree application module (isolated Git worktree lifecycle and in-memory git merge-tree preflight).
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`. Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
Performance Characteristics: Runs entirely in memory in time proportional to the size of its input with no external network or disk waits. Part of the worktree application crate implementing isolated Git worktree lifecycle and in-memory git merge-tree preflight for parallel coding agents.
Architecture Layer: Application layer
Bounded Context: Worktree context
Team: Coordinator maintainers
Related Modules:
- Organizes `worktree_application_service` declarations inside the worktree application crate (isolated Git worktree lifecycle and in-memory git merge-tree preflight) under one clean module boundary.
- Keeps `worktree_application_service` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod worktree_application_service;

pub use worktree_application_service::WorktreeApplicationService;
