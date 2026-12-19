//! The nine MCP tools exposed by collie over stdio JSON-RPC 2.0.

/*
Purpose: Tool metadata entry for MCP `tools/list`.
*/
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ToolSpec {
    pub name: &'static str,
    pub description: &'static str,
}

/// All nine coordinator MCP tools in canonical display order.
pub const MCP_TOOLS: [ToolSpec; 9] = [
    ToolSpec {
        name: "collie_lead",
        description: "Claim, renew (heartbeat), transfer, release, or inspect leadership (with monotonic lead_epoch fencing) and switch lead/peer coordination mode.",
    },
    ToolSpec {
        name: "collie_task_create",
        description: "Create a task node in the dependency-aware DAG with optional depends_on blockers, target paths, and priority.",
    },
    ToolSpec {
        name: "collie_task_ready",
        description: "List unblocked, unclaimed tasks whose prerequisite dependencies are all landed.",
    },
    ToolSpec {
        name: "collie_claim",
        description: "Atomically claim an unblocked task, provision its isolated Git worktree, and acquire initial path/glob TTL leases.",
    },
    ToolSpec {
        name: "collie_lease",
        description: "Acquire, renew (heartbeat), inspect, or release exclusive write leases and shared read watches over paths or globs.",
    },
    ToolSpec {
        name: "collie_preflight",
        description: "Run zero-touch in-memory git merge-tree dry-runs against the base branch and every active sibling worktree.",
    },
    ToolSpec {
        name: "collie_handoff",
        description: "Release active leases and checkpoint a task and worktree (branch, commit SHA, receipt, notes) for review or another agent.",
    },
    ToolSpec {
        name: "collie_land",
        description: "Verify receipt, clean preflight, and lead_epoch (in lead mode), merge the task branch into base, release leases, and prune the worktree.",
    },
    ToolSpec {
        name: "collie_status",
        description: "Report full pack overview: coordination mode, active lead and lead_epoch, task DAG state, live leases with remaining TTL, and active or stale worktrees.",
    },
];
