//! Command-line interface for collie: all nine coordinator commands plus `mcp`, `setup`, and `doctor`.

use bridge_application::CoordinatorService;
use bridge_domain::HostKind;
use shared_api_domain::{CollieError, Json};

/*
Purpose: Parsed global options stripped before subcommand dispatch. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit. State persists in the repository git common directory SQLite WAL store with zero commit pollution and zero external servers.
Foreign Name: Not applicable: `GlobalArgs` is a native Rust item not exported over a C ABI boundary.
Lifting & Lowering: Translates between compact wire `Json` envelopes and strongly typed Rust domain primitives without external serialization crates.
Facade & Runtime: Thin presentation facade delegating all coordination rules to `CoordinatorService` without duplicating domain invariants.
Exported Methods: - None: `GlobalArgs` is a data-only type with no inherent methods.
Error Handling: Declaring `GlobalArgs` carries no error path of its own; fallible operations on `GlobalArgs` document and return typed `CollieError` or `std::io::Error` results.
Panic Safety: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
Performance Considerations: Runs entirely in memory in time proportional to the size of its input with no external network or disk waits.
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`.
Usage Context: - Parsed global options stripped before subcommand dispatch. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Fields Overview:
- `repo_dir`: Field of type `Option<String>` held by `GlobalArgs`.
- `pretty`: Field of type `bool` held by `GlobalArgs`.
- `rest`: Field of type `Vec<String>` held by `GlobalArgs`.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: No lifetime parameters: all fields, arguments, and returned values are owned without borrowed references.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GlobalArgs {
    pub repo_dir: Option<String>,
    pub pretty: bool,
    pub rest: Vec<String>,
}

/*
Purpose: Extracts global flags (`--repo`, `--pretty`) from any position before the subcommand. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
C Signature: Not applicable: `parse_global_args` is a native Rust item not exported over a C ABI boundary.
Foreign Name: Not applicable: `parse_global_args` is a native Rust item not exported over a C ABI boundary.
Ownership: Extracts global flags (`--repo`, `--pretty`) from any position before the subcommand. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Blocking: `parse_global_args` runs synchronously on the calling thread to completion with bounded local I/O.
Panic Safety: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
Status Codes: - Extracts global flags (`--repo`, `--pretty`) from any position before the subcommand. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
ABI Version: Not applicable: `parse_global_args` is a native Rust item not exported over a C ABI boundary.
Doc Lines: Extracts global flags (`--repo`, `--pretty`) from any position before the subcommand. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Parameters: - `args`: Input argument `args` of type `&[String]` passed to `parse_global_args`. Borrowed for the duration of the call.
Return Value: `Result<GlobalArgs, CollieError>` carrying `Ok` with the computed value when `parse_global_args` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
Side Effects: `parse_global_args` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state.
Performance Characteristics: Runs entirely in memory in time proportional to the size of its input with no external network or disk waits.
Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
Safety: Contains zero `unsafe` blocks; `#![forbid(unsafe_code)]` is enforced across both workspaces at compile time. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `parse_global_args` cannot complete.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub fn parse_global_args(args: &[String]) -> Result<GlobalArgs, CollieError> {
    let mut repo_dir = None;
    let mut pretty = false;
    let mut rest = Vec::new();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--repo" | "-C" => {
                let val = args
                    .get(i + 1)
                    .ok_or_else(|| CollieError::invalid("--repo requires a path argument"))?;
                repo_dir = Some(val.clone());
                i += 2;
            }
            "--pretty" => {
                pretty = true;
                i += 1;
            }
            _ => {
                rest.extend_from_slice(&args[i..]);
                break;
            }
        }
    }
    Ok(GlobalArgs {
        repo_dir,
        pretty,
        rest,
    })
}

/*
Purpose: Returns top-level CLI usage text. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
C Signature: Not applicable: `help_text` is a native Rust item not exported over a C ABI boundary.
Foreign Name: Not applicable: `help_text` is a native Rust item not exported over a C ABI boundary.
Ownership: Returns top-level CLI usage text. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Blocking: `help_text` runs synchronously on the calling thread to completion with bounded local I/O.
Panic Safety: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
Status Codes: - Returns top-level CLI usage text. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
ABI Version: Not applicable: `help_text` is a native Rust item not exported over a C ABI boundary.
Doc Lines: Returns top-level CLI usage text. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Parameters: None
Return Value: `&'static str` pointing to a static string literal with no runtime allocation.
Side Effects: `help_text` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state.
Performance Characteristics: Runs entirely in memory in time proportional to the size of its input with no external network or disk waits.
Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: Returns a `&'static str` constant with static lifetime; does not borrow from any runtime input.
Safety: Contains zero `unsafe` blocks; `#![forbid(unsafe_code)]` is enforced across both workspaces at compile time. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub fn help_text() -> &'static str {
    "collie — local-first, Git-native multi-agent worktree, TTL lease, task DAG, and leadership coordinator

USAGE:
  collie [--repo <path>] [--pretty] <command> [options]

COMMANDS:
  mcp                         Start the 9-tool stdio JSON-RPC 2.0 MCP server
  lead <action> [opts]        Manage leadership (claim|renew|transfer|release|status|set_mode)
  task create [opts]          Create a task node in the dependency DAG
  task ready                  List unblocked, claimable tasks
  claim [opts]                Claim a task, acquire leases, and provision a Git worktree
  lease <action> [opts]       Manage TTL leases (acquire|renew|release|inspect)
  preflight [opts]            Run in-memory git merge-tree dry-run against base & siblings
  handoff [opts]              Release leases and checkpoint task/worktree for review or transfer
  land [opts]                 Verify receipt & preflight, merge branch into base, prune worktree
  status                      Show pack overview: lead, tasks, leases, worktrees, stale check
  setup --host <name>         Register collie MCP server in a local agent host config
  doctor                      Verify git >= 2.38, repository state, and optional echo bus

GLOBAL OPTIONS:
  --repo, -C <path>           Target Git repository directory (defaults to current directory)
  --pretty                    Pretty-print JSON output
  -h, --help                  Print this help text
  -V, --version               Print version"
}

/*
Purpose: CLI facade executing parsed subcommands against a wired `CoordinatorService`. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit. State persists in the repository git common directory SQLite WAL store with zero commit pollution and zero external servers.
Foreign Name: Not applicable: `CliApi` is a native Rust item not exported over a C ABI boundary.
Lifting & Lowering: Translates between compact wire `Json` envelopes and strongly typed Rust domain primitives without external serialization crates.
Facade & Runtime: Thin presentation facade delegating all coordination rules to `CoordinatorService` without duplicating domain invariants.
Exported Methods:
- `new`: Method implemented on `CliApi`.
- `execute`: Method implemented on `CliApi`.
- `run_lead`: Method implemented on `CliApi`.
- `run_task`: Method implemented on `CliApi`.
- `run_claim`: Method implemented on `CliApi`.
- `run_lease`: Method implemented on `CliApi`.
- `run_preflight`: Method implemented on `CliApi`.
- `run_handoff`: Method implemented on `CliApi`.
- `run_land`: Method implemented on `CliApi`.
- `run_setup`: Method implemented on `CliApi`.
- `run_doctor`: Method implemented on `CliApi`.
Error Handling: Declaring `CliApi` carries no error path of its own; fallible operations on `CliApi` document and return typed `CollieError` or `std::io::Error` results.
Panic Safety: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
Performance Considerations: Runs entirely in memory in time proportional to the size of its input with no external network or disk waits.
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`.
Usage Context: - CLI facade executing parsed subcommands against a wired `CoordinatorService`. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Fields Overview:
- `service`: Field of type `&'a CoordinatorService` held by `CliApi`.
- `binary_path`: Field of type `String` held by `CliApi`.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: Declares explicit lifetime parameter(s) `'a` tying borrowed fields or returned references to the referenced source.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub struct CliApi<'a> {
    service: &'a CoordinatorService,
    binary_path: String,
}

impl<'a> CliApi<'a> {
    /*
    Purpose: Creates a `CliApi` over `service` and the resolved `binary_path`. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Foreign Name: Not applicable: `new` is a native Rust item not exported over a C ABI boundary.
    Dispatch Class: Synchronous: `new` executes on the calling thread and returns once local work completes. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Parameters:
    - `service`: Input argument `service` of type `&'a CoordinatorService` passed to `new`. Borrowed for the duration of the call.
    - `binary_path`: Input argument `binary_path` of type `String` passed to `new`. Taken by value by the callee.
    Lifting & Lowering: Translates between compact wire `Json` envelopes and strongly typed Rust domain primitives without external serialization crates. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Delegation: Creates a `CliApi` over `service` and the resolved `binary_path`. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Return Value: `CliApi<'a>` borrowing directly from the receiver or input reference for the returned lifetime. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Error Handling: `new` is infallible and has no failure path that returns an error; its typed signature guarantees completion without panicking. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Panic Safety: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Side Effects: `new` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Performance Characteristics: Runs entirely in memory in time proportional to the size of its input with no external network or disk waits. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Cancellation & Abandonment: `new` runs synchronously on the calling thread to completion with bounded local I/O. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Correlation: Correlates every operation by JSON-RPC request id, task id, agent id, and monotonic leadership epoch.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: The returned `CliApi<'a>` borrows `service` for the explicit lifetime `'a`.
    Visibility: `new` is public API of its crate so upstream layers and the composition root can invoke it cleanly.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn new(service: &'a CoordinatorService, binary_path: String) -> CliApi<'a> {
        CliApi {
            service,
            binary_path,
        }
    }

    /*
    Purpose: Executes one non-MCP subcommand and returns its JSON result payload. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Foreign Name: Not applicable: `execute` is a native Rust item not exported over a C ABI boundary.
    Dispatch Class: Synchronous: `execute` executes on the calling thread and returns once local work completes. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Parameters: - `args`: Input argument `args` of type `&[String]` passed to `execute`. Borrowed for the duration of the call.
    Lifting & Lowering: Translates between compact wire `Json` envelopes and strongly typed Rust domain primitives without external serialization crates. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Delegation: Executes one non-MCP subcommand and returns its JSON result payload. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Return Value: `Result<Json, CollieError>` carrying `Ok` with the computed value when `execute` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `execute` refuses invalid input or encounters a storage or Git failure. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Panic Safety: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Side Effects: Delegates command execution through `CoordinatorService`, which may read or update local SQLite WAL state, manage Git worktrees, or write agent host configuration files.
    Performance Characteristics: Runtime cost is dominated by the delegated `CoordinatorService` operation (SQLite WAL, Git CLI, or host filesystem I/O). Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Thread Safety: Holds only an immutable shared reference to `CoordinatorService` and delegates to `Send + Sync` services, so concurrent calls are safe. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Cancellation & Abandonment: `execute` runs synchronously on the calling thread to completion with bounded local I/O. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Correlation: Correlates every operation by JSON-RPC request id, task id, agent id, and monotonic leadership epoch.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Visibility: `execute` is public API of its crate so upstream layers and the composition root can invoke it cleanly.
    Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `execute` cannot complete.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn execute(&self, args: &[String]) -> Result<Json, CollieError> {
        let Some(cmd) = args.first().map(String::as_str) else {
            return Err(CollieError::invalid(
                "missing command; run `collie --help` for usage",
            ));
        };
        let tail = &args[1..];
        match cmd {
            "lead" => self.run_lead(tail),
            "task" => self.run_task(tail),
            "claim" => self.run_claim(tail),
            "lease" => self.run_lease(tail),
            "preflight" => self.run_preflight(tail),
            "handoff" => self.run_handoff(tail),
            "land" => self.run_land(tail),
            "status" => self
                .service
                .dispatch_tool("collie_status", &Json::obj::<&str>([])),
            "setup" => self.run_setup(tail),
            "doctor" => self.run_doctor(),
            other => Err(CollieError::invalid(format!(
                "unknown command '{other}'; run `collie --help` for usage"
            ))),
        }
    }

    /*
    Purpose: Implements `run_lead` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Foreign Name: Not applicable: `run_lead` is a native Rust item not exported over a C ABI boundary.
    Dispatch Class: Synchronous: `run_lead` executes on the calling thread and returns once local work completes. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Parameters: - `args`: Input argument `args` of type `&[String]` passed to `run_lead`. Borrowed for the duration of the call.
    Lifting & Lowering: Translates between compact wire `Json` envelopes and strongly typed Rust domain primitives without external serialization crates. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Delegation: Implements `run_lead` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Return Value: `Result<Json, CollieError>` carrying `Ok` with the computed value when `run_lead` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `run_lead` refuses invalid input or encounters a storage or Git failure. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Panic Safety: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Side Effects: Delegates command execution through `CoordinatorService`, which may read or update SQLite state and Git worktrees. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Performance Characteristics: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Cancellation & Abandonment: `run_lead` runs synchronously on the calling thread to completion with bounded local I/O. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Correlation: Correlates every operation by JSON-RPC request id, task id, agent id, and monotonic leadership epoch.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Visibility: `run_lead` is a module-private helper scoped to `cli_api.rs` and not exposed outside its module. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `run_lead` cannot complete.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    fn run_lead(&self, args: &[String]) -> Result<Json, CollieError> {
        let mut action = "status".to_owned();
        let mut idx = 0;
        if let Some(first) = args.first()
            && !first.starts_with('-')
        {
            action = first.clone();
            idx = 1;
        }
        let mut obj = parse_flag_map(&args[idx..])?;
        obj.insert("action", Json::from(action));
        self.service.dispatch_tool("collie_lead", &obj)
    }

    /*
    Purpose: Implements `run_task` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Foreign Name: Not applicable: `run_task` is a native Rust item not exported over a C ABI boundary.
    Dispatch Class: Synchronous: `run_task` executes on the calling thread and returns once local work completes. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Parameters: - `args`: Input argument `args` of type `&[String]` passed to `run_task`. Borrowed for the duration of the call.
    Lifting & Lowering: Translates between compact wire `Json` envelopes and strongly typed Rust domain primitives without external serialization crates. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Delegation: Implements `run_task` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Return Value: `Result<Json, CollieError>` carrying `Ok` with the computed value when `run_task` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `run_task` refuses invalid input or encounters a storage or Git failure. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Panic Safety: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Side Effects: Delegates command execution through `CoordinatorService`, which may read or update SQLite state and Git worktrees. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Performance Characteristics: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Cancellation & Abandonment: `run_task` runs synchronously on the calling thread to completion with bounded local I/O. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Correlation: Correlates every operation by JSON-RPC request id, task id, agent id, and monotonic leadership epoch.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Visibility: `run_task` is a module-private helper scoped to `cli_api.rs` and not exposed outside its module. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `run_task` cannot complete.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    fn run_task(&self, args: &[String]) -> Result<Json, CollieError> {
        let sub = args.first().map(String::as_str).unwrap_or("");
        match sub {
            "create" => {
                let obj = parse_flag_map(&args[1..])?;
                self.service.dispatch_tool("collie_task_create", &obj)
            }
            "ready" => self
                .service
                .dispatch_tool("collie_task_ready", &Json::obj::<&str>([])),
            _ => Err(CollieError::invalid(
                "expected `collie task create ...` or `collie task ready`",
            )),
        }
    }

    /*
    Purpose: Implements `run_claim` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Foreign Name: Not applicable: `run_claim` is a native Rust item not exported over a C ABI boundary.
    Dispatch Class: Synchronous: `run_claim` executes on the calling thread and returns once local work completes. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Parameters: - `args`: Input argument `args` of type `&[String]` passed to `run_claim`. Borrowed for the duration of the call.
    Lifting & Lowering: Translates between compact wire `Json` envelopes and strongly typed Rust domain primitives without external serialization crates. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Delegation: Implements `run_claim` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Return Value: `Result<Json, CollieError>` carrying `Ok` with the computed value when `run_claim` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `run_claim` refuses invalid input or encounters a storage or Git failure. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Panic Safety: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Side Effects: Delegates command execution through `CoordinatorService`, which may read or update SQLite state and Git worktrees. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Performance Characteristics: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Cancellation & Abandonment: `run_claim` runs synchronously on the calling thread to completion with bounded local I/O. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Correlation: Correlates every operation by JSON-RPC request id, task id, agent id, and monotonic leadership epoch.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Visibility: `run_claim` is a module-private helper scoped to `cli_api.rs` and not exposed outside its module. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `run_claim` cannot complete.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    fn run_claim(&self, args: &[String]) -> Result<Json, CollieError> {
        let obj = parse_flag_map(args)?;
        self.service.dispatch_tool("collie_claim", &obj)
    }

    /*
    Purpose: Implements `run_lease` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Foreign Name: Not applicable: `run_lease` is a native Rust item not exported over a C ABI boundary.
    Dispatch Class: Synchronous: `run_lease` executes on the calling thread and returns once local work completes. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Parameters: - `args`: Input argument `args` of type `&[String]` passed to `run_lease`. Borrowed for the duration of the call.
    Lifting & Lowering: Translates between compact wire `Json` envelopes and strongly typed Rust domain primitives without external serialization crates. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Delegation: Implements `run_lease` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Return Value: `Result<Json, CollieError>` carrying `Ok` with the computed value when `run_lease` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `run_lease` refuses invalid input or encounters a storage or Git failure. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Panic Safety: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Side Effects: Delegates command execution through `CoordinatorService`, which may read or update SQLite state and Git worktrees. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Performance Characteristics: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Cancellation & Abandonment: `run_lease` runs synchronously on the calling thread to completion with bounded local I/O. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Correlation: Correlates every operation by JSON-RPC request id, task id, agent id, and monotonic leadership epoch.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Visibility: `run_lease` is a module-private helper scoped to `cli_api.rs` and not exposed outside its module. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `run_lease` cannot complete.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    fn run_lease(&self, args: &[String]) -> Result<Json, CollieError> {
        let mut action = "inspect".to_owned();
        let mut idx = 0;
        if let Some(first) = args.first()
            && !first.starts_with('-')
        {
            action = first.clone();
            idx = 1;
        }
        let mut obj = parse_flag_map(&args[idx..])?;
        obj.insert("action", Json::from(action));
        self.service.dispatch_tool("collie_lease", &obj)
    }

    /*
    Purpose: Implements `run_preflight` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Foreign Name: Not applicable: `run_preflight` is a native Rust item not exported over a C ABI boundary.
    Dispatch Class: Synchronous: `run_preflight` executes on the calling thread and returns once local work completes. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Parameters: - `args`: Input argument `args` of type `&[String]` passed to `run_preflight`. Borrowed for the duration of the call.
    Lifting & Lowering: Translates between compact wire `Json` envelopes and strongly typed Rust domain primitives without external serialization crates. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Delegation: Implements `run_preflight` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Return Value: `Result<Json, CollieError>` carrying `Ok` with the computed value when `run_preflight` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `run_preflight` refuses invalid input or encounters a storage or Git failure. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Panic Safety: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Side Effects: Delegates command execution through `CoordinatorService`, which may read or update SQLite state and Git worktrees. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Performance Characteristics: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Cancellation & Abandonment: `run_preflight` runs synchronously on the calling thread to completion with bounded local I/O. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Correlation: Correlates every operation by JSON-RPC request id, task id, agent id, and monotonic leadership epoch.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Visibility: `run_preflight` is a module-private helper scoped to `cli_api.rs` and not exposed outside its module. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `run_preflight` cannot complete.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    fn run_preflight(&self, args: &[String]) -> Result<Json, CollieError> {
        let obj = parse_flag_map(args)?;
        self.service.dispatch_tool("collie_preflight", &obj)
    }

    /*
    Purpose: Implements `run_handoff` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Foreign Name: Not applicable: `run_handoff` is a native Rust item not exported over a C ABI boundary.
    Dispatch Class: Synchronous: `run_handoff` executes on the calling thread and returns once local work completes. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Parameters: - `args`: Input argument `args` of type `&[String]` passed to `run_handoff`. Borrowed for the duration of the call.
    Lifting & Lowering: Translates between compact wire `Json` envelopes and strongly typed Rust domain primitives without external serialization crates. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Delegation: Implements `run_handoff` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Return Value: `Result<Json, CollieError>` carrying `Ok` with the computed value when `run_handoff` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `run_handoff` refuses invalid input or encounters a storage or Git failure. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Panic Safety: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Side Effects: Delegates command execution through `CoordinatorService`, which may read or update SQLite state and Git worktrees. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Performance Characteristics: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Cancellation & Abandonment: `run_handoff` runs synchronously on the calling thread to completion with bounded local I/O. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Correlation: Correlates every operation by JSON-RPC request id, task id, agent id, and monotonic leadership epoch.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Visibility: `run_handoff` is a module-private helper scoped to `cli_api.rs` and not exposed outside its module. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `run_handoff` cannot complete.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    fn run_handoff(&self, args: &[String]) -> Result<Json, CollieError> {
        let obj = parse_flag_map(args)?;
        self.service.dispatch_tool("collie_handoff", &obj)
    }

    /*
    Purpose: Implements `run_land` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Foreign Name: Not applicable: `run_land` is a native Rust item not exported over a C ABI boundary.
    Dispatch Class: Synchronous: `run_land` executes on the calling thread and returns once local work completes. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Parameters: - `args`: Input argument `args` of type `&[String]` passed to `run_land`. Borrowed for the duration of the call.
    Lifting & Lowering: Translates between compact wire `Json` envelopes and strongly typed Rust domain primitives without external serialization crates. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Delegation: Implements `run_land` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Return Value: `Result<Json, CollieError>` carrying `Ok` with the computed value when `run_land` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `run_land` refuses invalid input or encounters a storage or Git failure. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Panic Safety: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Side Effects: Delegates command execution through `CoordinatorService`, which may read or update SQLite state and Git worktrees. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Performance Characteristics: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Cancellation & Abandonment: `run_land` runs synchronously on the calling thread to completion with bounded local I/O. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Correlation: Correlates every operation by JSON-RPC request id, task id, agent id, and monotonic leadership epoch.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Visibility: `run_land` is a module-private helper scoped to `cli_api.rs` and not exposed outside its module. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `run_land` cannot complete.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    fn run_land(&self, args: &[String]) -> Result<Json, CollieError> {
        let obj = parse_flag_map(args)?;
        self.service.dispatch_tool("collie_land", &obj)
    }

    /*
    Purpose: Implements `run_setup` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Foreign Name: Not applicable: `run_setup` is a native Rust item not exported over a C ABI boundary.
    Dispatch Class: Synchronous: `run_setup` executes on the calling thread and returns once local work completes. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Parameters: - `args`: Input argument `args` of type `&[String]` passed to `run_setup`. Borrowed for the duration of the call.
    Lifting & Lowering: Translates between compact wire `Json` envelopes and strongly typed Rust domain primitives without external serialization crates. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Delegation: Implements `run_setup` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Return Value: `Result<Json, CollieError>` carrying `Ok` with the computed value when `run_setup` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `run_setup` refuses invalid input or encounters a storage or Git failure. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Panic Safety: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Side Effects: Delegates command execution through `CoordinatorService`, which may read or update SQLite state and Git worktrees. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Performance Characteristics: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Cancellation & Abandonment: `run_setup` runs synchronously on the calling thread to completion with bounded local I/O. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Correlation: Correlates every operation by JSON-RPC request id, task id, agent id, and monotonic leadership epoch.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Visibility: `run_setup` is a module-private helper scoped to `cli_api.rs` and not exposed outside its module. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `run_setup` cannot complete.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    fn run_setup(&self, args: &[String]) -> Result<Json, CollieError> {
        let obj = parse_flag_map(args)?;
        let dry_run = obj.get("dry_run").and_then(Json::as_bool).unwrap_or(false);
        let host_raw = obj.get("host").and_then(Json::as_str).ok_or_else(|| {
            CollieError::invalid("setup requires --host <claude|codex|cursor|agy|dsh|gemini|all>")
        })?;
        if host_raw.eq_ignore_ascii_case("all") {
            let mut items = Vec::new();
            for host in HostKind::ALL {
                let outcome = self.service.setup_host(host, &self.binary_path, dry_run)?;
                items.push(outcome.to_json());
            }
            return Ok(Json::obj([("configured", Json::Array(items))]));
        }
        let host = HostKind::parse(host_raw)?;
        let outcome = self.service.setup_host(host, &self.binary_path, dry_run)?;
        Ok(outcome.to_json())
    }

    /*
    Purpose: Implements `run_doctor` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Foreign Name: Not applicable: `run_doctor` is a native Rust item not exported over a C ABI boundary.
    Dispatch Class: Synchronous: `run_doctor` executes on the calling thread and returns once local work completes. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Parameters: None
    Lifting & Lowering: Translates between compact wire `Json` envelopes and strongly typed Rust domain primitives without external serialization crates. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Delegation: Implements `run_doctor` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Return Value: `Result<Json, CollieError>` carrying `Ok` with the computed value when `run_doctor` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `run_doctor` refuses invalid input or encounters a storage or Git failure. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Panic Safety: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Side Effects: Delegates command execution through `CoordinatorService`, which may read or update SQLite state and Git worktrees. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Performance Characteristics: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Cancellation & Abandonment: `run_doctor` runs synchronously on the calling thread to completion with bounded local I/O. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Correlation: Correlates every operation by JSON-RPC request id, task id, agent id, and monotonic leadership epoch.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Visibility: `run_doctor` is a module-private helper scoped to `cli_api.rs` and not exposed outside its module. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `run_doctor` cannot complete.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    fn run_doctor(&self) -> Result<Json, CollieError> {
        let checks = self.service.doctor();
        let all_ok = checks.iter().all(|c| c.ok);
        let items: Vec<Json> = checks.iter().map(|c| c.to_json()).collect();
        Ok(Json::obj([
            ("ok", Json::from(all_ok)),
            ("checks", Json::Array(items)),
        ]))
    }
}

/*
Purpose: Converts CLI `--flag value` arguments into a JSON object matching the MCP tool parameter schema. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
C Signature: Not applicable: `parse_flag_map` is a native Rust item not exported over a C ABI boundary.
Foreign Name: Not applicable: `parse_flag_map` is a native Rust item not exported over a C ABI boundary.
Ownership: Converts CLI `--flag value` arguments into a JSON object matching the MCP tool parameter schema. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Blocking: `parse_flag_map` runs synchronously on the calling thread to completion with bounded local I/O.
Panic Safety: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
Status Codes: - Converts CLI `--flag value` arguments into a JSON object matching the MCP tool parameter schema. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
ABI Version: Not applicable: `parse_flag_map` is a native Rust item not exported over a C ABI boundary.
Doc Lines: Converts CLI `--flag value` arguments into a JSON object matching the MCP tool parameter schema. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Parameters: - `args`: Input argument `args` of type `&[String]` passed to `parse_flag_map`. Borrowed for the duration of the call.
Return Value: `Result<Json, CollieError>` carrying `Ok` with the computed value when `parse_flag_map` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
Side Effects: `parse_flag_map` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state.
Performance Characteristics: Runs entirely in memory in time proportional to the size of its input with no external network or disk waits.
Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
Safety: Contains zero `unsafe` blocks; `#![forbid(unsafe_code)]` is enforced across both workspaces at compile time. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `parse_flag_map` cannot complete.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
fn parse_flag_map(args: &[String]) -> Result<Json, CollieError> {
    let mut obj = Json::obj::<&str>([]);
    let mut list_fields: Vec<(String, Vec<Json>)> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let flag = args[i].as_str();
        let Some(raw_key) = flag.strip_prefix("--") else {
            return Err(CollieError::invalid(format!(
                "unexpected positional argument '{flag}'; use --flag value syntax"
            )));
        };
        let key = raw_key.replace('-', "_");
        match key.as_str() {
            "ready_to_land" | "no_worktree" | "dry_run" => {
                obj.insert(key, Json::from(true));
                i += 1;
            }
            "no_siblings" => {
                obj.insert("include_siblings", Json::from(false));
                i += 1;
            }
            "path" | "paths" | "depends_on" | "dep" => {
                let val = args
                    .get(i + 1)
                    .ok_or_else(|| CollieError::invalid(format!("{flag} requires a value")))?;
                let target_key = if key == "dep" || key == "depends_on" {
                    "depends_on"
                } else {
                    "paths"
                };
                for piece in val.split(',').map(str::trim).filter(|s| !s.is_empty()) {
                    if let Some((_, items)) = list_fields.iter_mut().find(|(k, _)| k == target_key)
                    {
                        items.push(Json::from(piece));
                    } else {
                        list_fields.push((target_key.to_owned(), vec![Json::from(piece)]));
                    }
                }
                i += 2;
            }
            "priority" | "ttl_secs" | "ttl" | "lead_epoch" | "epoch" => {
                let val = args
                    .get(i + 1)
                    .ok_or_else(|| CollieError::invalid(format!("{flag} requires an integer")))?;
                let num = val.parse::<u64>().map_err(|_| {
                    CollieError::invalid(format!(
                        "{flag} expects a non-negative integer, got '{val}'"
                    ))
                })?;
                let target_key = match key.as_str() {
                    "ttl" => "ttl_secs",
                    "epoch" => "lead_epoch",
                    other => other,
                };
                obj.insert(target_key, Json::from(num));
                i += 2;
            }
            _ => {
                let val = args
                    .get(i + 1)
                    .ok_or_else(|| CollieError::invalid(format!("{flag} requires a value")))?;
                let target_key = match key.as_str() {
                    "task" | "id" => "task_id",
                    "base" => "base_branch",
                    "sha" => "commit_sha",
                    "test" => "test_command",
                    other => other,
                };
                obj.insert(target_key, Json::from(val.as_str()));
                i += 2;
            }
        }
    }
    for (k, items) in list_fields {
        obj.insert(k, Json::Array(items));
    }
    Ok(obj)
}
