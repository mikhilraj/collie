<p align="center">
  <img src="docs/collie-banner.svg" alt="Collie — Local-first Git-native multi-agent coordinator" width="840"/>
</p>

<p align="center">
  <a href="https://github.com/mikhilraj/collie/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/mikhilraj/collie/ci.yml?style=flat-square&label=CI" alt="CI"/></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-Apache--2.0%20%2B%20NOTICE-111827?style=flat-square" alt="Apache-2.0"/></a>
  <img src="https://img.shields.io/badge/rust-1.85%2B-111827?style=flat-square" alt="Rust 1.85+"/>
  <img src="https://img.shields.io/badge/MCP-9%20tools-0f766e?style=flat-square" alt="9 MCP tools"/>
</p>

<p align="center">
  <strong>Worktree isolation, heartbeat TTL leases, dependency-aware task DAGs, and speculative merge-tree preflight — in one zero-server Rust binary.</strong>
</p>

> [!IMPORTANT]
> **Zero external databases · Zero commit pollution.** Collie stores its entire SQLite WAL state inside the repository's shared `<common-git-dir>/collie/state.db` (`git rev-parse --git-common-dir`), so every linked worktree shares one atomic source of truth without leaving a single untracked file in any branch.

---

## ◆ Why Collie

Running multiple coding agents (Claude Code, Codex, Cursor, AGY, DSH, Gemini CLI) in parallel breaks down fast without coordination: two agents edit the same crate, stale locks wedge after a crash, or conflicting branches only surface at merge time.

Collie unifies five coordination primitives behind one CLI and nine-tool stdio MCP server:

- **Shared `.git/collie/` State** — Resolves `git rev-parse --git-common-dir` so primary and linked worktrees read and write the exact same WAL SQLite store (`BEGIN IMMEDIATE` transactions, `0700` directory permissions).
- **Heartbeat TTL Leases** — Exclusive write leases and shared read watches over normalized paths and globs (`sdk/crates/router/**`, `Cargo.toml`). Crashed agents auto-expire cleanly; overlapping globs fail fast with exact conflict owner and remaining TTL.
- **Speculative `git merge-tree` Preflight** — Runs zero-touch in-memory `git merge-tree --write-tree` against both `base` and every active sibling branch, surfacing exact conflicting files before landing.
- **Dependency-Aware Task DAG** — Hash-addressed task IDs (`cl-<8hex>`), cycle detection, atomic `collie_claim`, required verification receipts (`commit_sha` + test summary), and automatic downstream unblocking on land.
- **Lease-Backed Leadership (`lead_epoch` Fencing) & `peer` Mode** — In `lead` mode, one active Lead holds a TTL lease backed by a monotonic `lead_epoch` fencing token (preventing split-brain landings with `STALE_LEAD_EPOCH`) and supports voluntary `transfer` plus timeout failover. Switch to `peer` mode for leaderless landing serialized through an atomic SQLite `land_lock`.

---

## ◆ Architecture

```mermaid
flowchart LR
    subgraph Pack["Parallel Coding Agents (Isolated Git Worktrees)"]
        A1["Agent 1<br/>collie/cl-a1b2c3d4"]
        A2["Agent 2<br/>collie/cl-e5f6a7b8"]
        A3["Lead / Reviewer<br/>lead_epoch = N"]
    end

    subgraph Collie["collie (Single Rust Binary · .git/collie/state.db)"]
        DAG["1. Task DAG<br/>open → claimed → handoff → landed"]
        LEASE["2. TTL Leases & Lead Fencing<br/>exclusive · shared · lead_epoch"]
        WT["3. Worktree Lifecycle<br/>provision · status · land · prune"]
        PRE["4. Speculative Preflight<br/>in-memory git merge-tree"]
    end

    A1 & A2 & A3 -->|"stdio MCP / CLI"| Collie
    DAG --> LEASE --> WT --> PRE
```

> [!NOTE]
> Collie works 100% standalone. If `ECHO_SOCKET` is set in the environment, Collie optionally broadcasts best-effort `lead_changed`, `lease_conflict`, `ready_to_land`, and `task_unblocked` events onto a local `echo/v1` Unix socket without adding any hard dependency.

---

## ◆ Quick Start

### ▸ Build and Install

```bash
cargo install --path sdk --locked
collie doctor
```

### ▸ Register with Your Coding Agent Host

```bash
collie setup --host claude   # also supports: codex, cursor, agy, dsh, gemini, all
```

### ▸ Run a Full Multi-Agent Workflow

```bash
# 1. Claim fenced leadership (lead mode is default; use `collie lead set_mode --mode peer` for peer mode)
collie lead claim --agent opus-lead --ttl 120

# 2. Create tasks with dependency edges and target path globs
collie task create --title "Refactor router" --paths "sdk/crates/router/**" --priority 90
collie task create --title "Wire integration tests" --depends-on cl-a1b2c3d4 --paths "sdk/tests/**"

# 3. Claim an unblocked task -> acquires exclusive TTL leases + provisions isolated Git worktree
collie claim --task cl-a1b2c3d4 --agent worker-1

# 4. Run zero-touch in-memory merge-tree preflight against main and active siblings
collie preflight --task cl-a1b2c3d4

# 5. Checkpoint with verification receipt and release leases
collie handoff --task cl-a1b2c3d4 --agent worker-1 \
  --sha <commit-sha> --test "cargo test --workspace" --summary "42 passed" --ready-to-land

# 6. Land into base branch, prune worktree + branch, and auto-unblock downstream tasks
collie land --task cl-a1b2c3d4 --agent opus-lead --epoch 1
```

---

## ◆ MCP Tool Surface (9 Tools)

Start the stdio JSON-RPC 2.0 MCP server with `collie mcp` (or `collie --repo /path/to/repo mcp`).

| Tool | Purpose |
| :--- | :--- |
| `collie_lead` | Claim, renew (heartbeat), transfer, release, or inspect leadership (`lead_epoch` fencing) and switch `lead` / `peer` mode |
| `collie_task_create` | Create a task node with optional `depends_on` blockers, target paths/globs, and priority |
| `collie_task_ready` | List unblocked, claimable tasks whose prerequisite dependencies have all landed |
| `collie_claim` | Atomically claim a task, acquire exclusive TTL leases, and provision its isolated Git worktree |
| `collie_lease` | Acquire, renew (heartbeat), release, or inspect exclusive write leases and shared read watches |
| `collie_preflight` | Run zero-touch in-memory `git merge-tree --write-tree` dry-runs against base and sibling branches |
| `collie_handoff` | Release active leases and record a checkpoint or `ready_to_land` receipt for review or transfer |
| `collie_land` | Verify receipt, clean preflight, and `lead_epoch` (in `lead` mode), merge into base, release leases, and prune worktree |
| `collie_status` | Full pack snapshot: active lead & `lead_epoch`, task DAG, ready queue, live leases with TTL, and active or stale worktrees |

---

## ◆ Error Registry

Every failure returns a stable machine-readable `error_code` (and `isError: true` over MCP):

| Code | Meaning |
| :--- | :--- |
| `STALE_LEAD_EPOCH` | Supplied `lead_epoch` does not match the current leadership fencing epoch |
| `LEAD_REQUIRED` | Action requires the active lead holding a live lease in `lead` mode |
| `LEASE_CONFLICT` | Requested path or glob overlaps an active conflicting lease (reports holder & remaining TTL) |
| `TASK_BLOCKED` | One or more prerequisite tasks in `depends_on` have not yet landed |
| `TASK_ALREADY_CLAIMED` | Task is already claimed by another agent |
| `CYCLE_DETECTED` | Dependency edge would introduce a cycle into the task DAG |
| `MERGE_CONFLICT` | `git merge-tree` detected conflicting files against the target branch |
| `WORKTREE_DIRTY` | Worktree contains uncommitted changes that must be committed or cleaned before landing |
| `RECEIPT_REQUIRED` | Landing requires a verification receipt (`commit_sha` + test command or summary) |

---

## ◆ Workspace Layout

| Workspace | Crates | Dependencies |
| :--- | :--- | :--- |
| `contracts/` | `shared-api-domain` | Pure Rust stdlib (zero external crates) |
| `sdk/crates/tasks/` | `tasks-domain`, `tasks-application`, `tasks-infrastructure` | Domain & Application pure stdlib · Infrastructure uses bundled `rusqlite` |
| `sdk/crates/leases/` | `leases-domain`, `leases-application`, `leases-infrastructure` | Domain & Application pure stdlib · Infrastructure uses bundled `rusqlite` |
| `sdk/crates/worktree/` | `worktree-domain`, `worktree-application`, `worktree-infrastructure` | Pure Rust stdlib (`git` CLI adapter, zero shell interpolation) |
| `sdk/crates/bridge/` | `bridge-domain`, `bridge-application`, `bridge-infrastructure`, `bridge-presentation` | Domain, Application, Presentation pure stdlib · Infrastructure uses bundled `rusqlite` |

---

## ◆ License

Licensed under the **Apache License, Version 2.0** — see [LICENSE](LICENSE) and [NOTICE](NOTICE).
