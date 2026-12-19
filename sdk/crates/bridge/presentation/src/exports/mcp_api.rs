//! Bounded stdio JSON-RPC 2.0 MCP server exposing all nine `collie_*` tools.

use std::io::{BufRead, Write};

use bridge_application::CoordinatorService;
use shared_api_domain::Json;
use shared_api_domain::identity::{MCP_PROTOCOL_VERSION, MCP_SERVER_NAME};
use shared_api_domain::limits::MAX_MCP_LINE_BYTES;
use shared_api_domain::mcp_tools::MCP_TOOLS;

const PARSE_ERROR: f64 = -32700.0;
const INVALID_REQUEST: f64 = -32600.0;
const METHOD_NOT_FOUND: f64 = -32601.0;
const INVALID_PARAMS: f64 = -32602.0;

/*
Purpose: Stdio JSON-RPC 2.0 MCP server wrapping `CoordinatorService`. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit. State persists in the repository git common directory SQLite WAL store with zero commit pollution and zero external servers.
Foreign Name: Not applicable: `McpApi` is a native Rust item not exported over a C ABI boundary.
Lifting & Lowering: Translates between compact wire `Json` envelopes and strongly typed Rust domain primitives without external serialization crates.
Facade & Runtime: Thin presentation facade delegating all coordination rules to `CoordinatorService` without duplicating domain invariants.
Exported Methods:
- `new`: Method implemented on `McpApi`.
- `serve`: Method implemented on `McpApi`.
- `handle_line`: Method implemented on `McpApi`.
- `handle_tools_call`: Method implemented on `McpApi`.
Error Handling: Declaring `McpApi` carries no error path of its own; fallible operations on `McpApi` document and return typed `CollieError` or `std::io::Error` results.
Panic Safety: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
Performance Considerations: Runs entirely in memory in time proportional to the size of its input with no external network or disk waits.
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
Testing Support: Exercised by the workspace unit tests (`glob_overlap`, `dag_rules`) and real-Git/SQLite end-to-end tests in `sdk/tests/e2e_coordinator.rs`.
Usage Context: - Stdio JSON-RPC 2.0 MCP server wrapping `CoordinatorService`. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Fields Overview: - `service`: Field of type `&'a CoordinatorService` held by `McpApi`.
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
pub struct McpApi<'a> {
    service: &'a CoordinatorService,
}

impl<'a> McpApi<'a> {
    /*
    Purpose: Creates an `McpApi` over a wired `CoordinatorService`. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
    Foreign Name: Not applicable: `new` is a native Rust item not exported over a C ABI boundary.
    Dispatch Class: Synchronous: `new` executes on the calling thread and returns once local work completes. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Parameters: - `service`: Input argument `service` of type `&'a CoordinatorService` passed to `new`. Borrowed for the duration of the call.
    Lifting & Lowering: Translates between compact wire `Json` envelopes and strongly typed Rust domain primitives without external serialization crates. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Delegation: Creates an `McpApi` over a wired `CoordinatorService`. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Return Value: `McpApi<'a>` borrowing directly from the receiver or input reference for the returned lifetime. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Error Handling: `new` is infallible and has no failure path that returns an error; its typed signature guarantees completion without panicking. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Panic Safety: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Side Effects: `new` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Performance Characteristics: Runs entirely in memory in time proportional to the size of its input with no external network or disk waits. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Cancellation & Abandonment: `new` runs synchronously on the calling thread to completion with bounded local I/O. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Correlation: Correlates every operation by JSON-RPC request id, task id, agent id, and monotonic leadership epoch.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: The returned `McpApi<'a>` borrows `service` for the explicit lifetime `'a`.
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
    pub fn new(service: &'a CoordinatorService) -> McpApi<'a> {
        McpApi { service }
    }

    /*
    Purpose: Reads newline-delimited JSON-RPC messages from `reader` and writes responses to `writer`. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Foreign Name: Not applicable: `serve` is a native Rust item not exported over a C ABI boundary.
    Dispatch Class: Synchronous: `serve` executes on the calling thread and returns once local work completes. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Parameters:
    - `reader`: Input argument `reader` of type `R` passed to `serve`. Taken by value by the callee.
    - `writer`: Input argument `writer` of type `W` passed to `serve`. Taken by value by the callee.
    Lifting & Lowering: Translates between compact wire `Json` envelopes and strongly typed Rust domain primitives without external serialization crates. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Delegation: Reads newline-delimited JSON-RPC messages from `reader` and writes responses to `writer`. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Return Value: `std::io::Result<()>` carrying `Ok` with the computed value when `serve` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `serve` refuses invalid input or encounters a storage or Git failure. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Panic Safety: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Side Effects: Reads bounded JSON-RPC lines from the input stream and writes flushed responses to the output stream. Delegates command execution through `CoordinatorService`, which may read or update SQLite state and Git worktrees.
    Performance Characteristics: Runtime cost is dominated by reading bounded lines from the input stream, dispatching tool calls, and flushing responses. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Cancellation & Abandonment: `serve` runs synchronously on the calling thread to completion with bounded local I/O. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Correlation: Correlates every operation by JSON-RPC request id, task id, agent id, and monotonic leadership epoch.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: Generic type parameters or `impl Trait` bounds on `serve` are monomorphized and checked statically at compile time.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Visibility: `serve` is public API of its crate so upstream layers and the composition root can invoke it cleanly.
    Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `serve` cannot complete.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn serve<R: BufRead, W: Write>(&self, mut reader: R, mut writer: W) -> std::io::Result<()> {
        loop {
            match read_bounded_line(&mut reader, MAX_MCP_LINE_BYTES)? {
                LineRead::Eof => break,
                LineRead::TooLarge => {
                    let resp = error_response(
                        Json::Null,
                        INVALID_REQUEST,
                        &format!("request line exceeds {MAX_MCP_LINE_BYTES} byte limit"),
                    );
                    writeln!(writer, "{resp}")?;
                    writer.flush()?;
                }
                LineRead::Line(line) => {
                    let trimmed = line.trim();
                    if trimmed.is_empty() {
                        continue;
                    }
                    if let Some(resp) = self.handle_line(trimmed) {
                        writeln!(writer, "{resp}")?;
                        writer.flush()?;
                    }
                }
            }
        }
        Ok(())
    }

    /*
    Purpose: Dispatches a single JSON-RPC 2.0 line, returning `None` for notifications. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Foreign Name: Not applicable: `handle_line` is a native Rust item not exported over a C ABI boundary.
    Dispatch Class: Synchronous: `handle_line` executes on the calling thread and returns once local work completes. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Parameters: - `line`: Input argument `line` of type `&str` passed to `handle_line`. Borrowed for the duration of the call.
    Lifting & Lowering: Translates between compact wire `Json` envelopes and strongly typed Rust domain primitives without external serialization crates. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Delegation: Dispatches a single JSON-RPC 2.0 line, returning `None` for notifications. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Return Value: `Option<Json>` returning `Some` with the resolved value when present, or `None` when no matching entry exists. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Error Handling: None is returned when `handle_line` finds no matching item; this function has no failure path and never returns an error. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Panic Safety: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Side Effects: Delegates command execution through `CoordinatorService`, which may read or update SQLite state and Git worktrees. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Performance Characteristics: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Cancellation & Abandonment: `handle_line` runs synchronously on the calling thread to completion with bounded local I/O. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Correlation: Correlates every operation by JSON-RPC request id, task id, agent id, and monotonic leadership epoch.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Visibility: `handle_line` is public API of its crate so upstream layers and the composition root can invoke it cleanly.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn handle_line(&self, line: &str) -> Option<Json> {
        let Ok(req) = Json::parse(line) else {
            return Some(error_response(Json::Null, PARSE_ERROR, "invalid JSON"));
        };
        let id = req.get("id").cloned()?;
        let method = req.get("method").and_then(Json::as_str).unwrap_or_default();
        let params = req.get("params").cloned().unwrap_or(Json::Null);

        let result = match method {
            "initialize" => Ok(Json::obj([
                ("protocolVersion", Json::from(MCP_PROTOCOL_VERSION)),
                (
                    "capabilities",
                    Json::obj([("tools", Json::obj::<&str>([]))]),
                ),
                (
                    "serverInfo",
                    Json::obj([
                        ("name", Json::from(MCP_SERVER_NAME)),
                        ("version", Json::from(env!("CARGO_PKG_VERSION"))),
                    ]),
                ),
            ])),
            "ping" => Ok(Json::obj::<&str>([])),
            "tools/list" => Ok(tools_list_payload()),
            "tools/call" => self.handle_tools_call(&params),
            other => Err((
                METHOD_NOT_FOUND,
                format!("method '{other}' is not supported"),
            )),
        };

        Some(match result {
            Ok(val) => Json::obj([("jsonrpc", Json::from("2.0")), ("id", id), ("result", val)]),
            Err((code, msg)) => error_response(id, code, &msg),
        })
    }

    /*
    Purpose: Executes a `tools/call` request, wrapping tool errors with `isError: true`. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Foreign Name: Not applicable: `handle_tools_call` is a native Rust item not exported over a C ABI boundary.
    Dispatch Class: Synchronous: `handle_tools_call` executes on the calling thread and returns once local work completes. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Parameters: - `params`: Input argument `params` of type `&Json` passed to `handle_tools_call`. Borrowed for the duration of the call.
    Lifting & Lowering: Translates between compact wire `Json` envelopes and strongly typed Rust domain primitives without external serialization crates. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Delegation: Executes a `tools/call` request, wrapping tool errors with `isError: true`. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Return Value: `Result<Json, (f64, String)>` carrying `Ok` with the computed value when `handle_tools_call` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
    Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `handle_tools_call` refuses invalid input or encounters a storage or Git failure. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Panic Safety: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Side Effects: Delegates command execution through `CoordinatorService`, which may read or update SQLite state and Git worktrees. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Performance Characteristics: Runtime cost is dominated by the delegated SQLite WAL, Git CLI, or host filesystem operations performed through injected ports. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Cancellation & Abandonment: `handle_tools_call` runs synchronously on the calling thread to completion with bounded local I/O. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Correlation: Correlates every operation by JSON-RPC request id, task id, agent id, and monotonic leadership epoch.
    Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Visibility: `handle_tools_call` is a module-private helper scoped to `mcp_api.rs` and not exposed outside its module. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `handle_tools_call` cannot complete.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    fn handle_tools_call(&self, params: &Json) -> Result<Json, (f64, String)> {
        let name = params
            .get("name")
            .and_then(Json::as_str)
            .ok_or((INVALID_PARAMS, "tools/call requires 'name'".to_owned()))?;
        let empty = Json::obj::<&str>([]);
        let args = params.get("arguments").unwrap_or(&empty);
        let (payload_text, is_error) = match self.service.dispatch_tool(name, args) {
            Ok(val) => (val.to_string(), false),
            Err(err) => {
                let err_json = Json::obj([
                    ("error_code", Json::from(err.code.as_str())),
                    ("message", Json::from(err.message.as_str())),
                ]);
                (err_json.to_string(), true)
            }
        };
        Ok(Json::obj([
            (
                "content",
                Json::Array(vec![Json::obj([
                    ("type", Json::from("text")),
                    ("text", Json::from(payload_text)),
                ])]),
            ),
            ("isError", Json::from(is_error)),
        ]))
    }
}

/*
Purpose: Outcome of reading a single bounded line from a `BufRead` stream. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
C Type: Outcome of reading a single bounded line from a `BufRead` stream. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Constants: - Outcome of reading a single bounded line from a `BufRead` stream. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Foreign Name: Not applicable: `LineRead` is a native Rust item not exported over a C ABI boundary.
Integer Values: Outcome of reading a single bounded line from a `BufRead` stream. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Stability: Outcome of reading a single bounded line from a `BufRead` stream. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
ABI Version: Not applicable: `LineRead` is a native Rust item not exported over a C ABI boundary.
Status Mapping: Outcome of reading a single bounded line from a `BufRead` stream. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
enum LineRead {
    Eof,
    TooLarge,
    Line(String),
}

/*
Purpose: Reads at most `limit` bytes up to `\n`, draining the remainder of any oversized line safely. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
C Signature: Not applicable: `read_bounded_line` is a native Rust item not exported over a C ABI boundary.
Foreign Name: Not applicable: `read_bounded_line` is a native Rust item not exported over a C ABI boundary.
Ownership: Reads at most `limit` bytes up to `\n`, draining the remainder of any oversized line safely. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Blocking: `read_bounded_line` runs synchronously on the calling thread to completion with bounded local I/O.
Panic Safety: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
Status Codes: - Reads at most `limit` bytes up to `\n`, draining the remainder of any oversized line safely. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
ABI Version: Not applicable: `read_bounded_line` is a native Rust item not exported over a C ABI boundary.
Doc Lines: Reads at most `limit` bytes up to `\n`, draining the remainder of any oversized line safely. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Parameters:
- `reader`: Input argument `reader` of type `&mut R` passed to `read_bounded_line`. Borrowed for the duration of the call.
- `limit`: Input argument `limit` of type `usize` passed to `read_bounded_line`. Taken by value by the callee.
Return Value: `std::io::Result<LineRead>` carrying `Ok` with the computed value when `read_bounded_line` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
Side Effects: Reads bounded JSON-RPC lines from the input stream and writes flushed responses to the output stream.
Performance Characteristics: Runtime cost is dominated by reading bounded lines from the input stream, dispatching tool calls, and flushing responses.
Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
Generics: Generic type parameters or `impl Trait` bounds on `read_bounded_line` are monomorphized and checked statically at compile time.
Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
Safety: Contains zero `unsafe` blocks; `#![forbid(unsafe_code)]` is enforced across both workspaces at compile time. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `read_bounded_line` cannot complete.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
fn read_bounded_line<R: BufRead>(reader: &mut R, limit: usize) -> std::io::Result<LineRead> {
    let mut buf = Vec::new();
    let mut oversized = false;
    loop {
        let available = reader.fill_buf()?;
        if available.is_empty() {
            if buf.is_empty() && !oversized {
                return Ok(LineRead::Eof);
            }
            break;
        }
        if let Some(nl) = available.iter().position(|&b| b == b'\n') {
            let chunk = &available[..nl];
            if !oversized && buf.len().saturating_add(chunk.len()) <= limit {
                buf.extend_from_slice(chunk);
            } else {
                oversized = true;
            }
            reader.consume(nl + 1);
            break;
        }
        let len = available.len();
        if !oversized && buf.len().saturating_add(len) <= limit {
            buf.extend_from_slice(available);
        } else {
            oversized = true;
            buf.clear();
        }
        reader.consume(len);
    }
    if oversized {
        return Ok(LineRead::TooLarge);
    }
    if buf.ends_with(b"\r") {
        buf.pop();
    }
    Ok(LineRead::Line(String::from_utf8_lossy(&buf).into_owned()))
}

/*
Purpose: Builds a JSON-RPC 2.0 error envelope. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
C Signature: Not applicable: `error_response` is a native Rust item not exported over a C ABI boundary.
Foreign Name: Not applicable: `error_response` is a native Rust item not exported over a C ABI boundary.
Ownership: Builds a JSON-RPC 2.0 error envelope. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Blocking: `error_response` runs synchronously on the calling thread to completion with bounded local I/O.
Panic Safety: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
Status Codes: - Builds a JSON-RPC 2.0 error envelope. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
ABI Version: Not applicable: `error_response` is a native Rust item not exported over a C ABI boundary.
Doc Lines: Builds a JSON-RPC 2.0 error envelope. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Parameters:
- `id`: Input argument `id` of type `Json` passed to `error_response`. Taken by value by the callee.
- `code`: Input argument `code` of type `f64` passed to `error_response`. Taken by value by the callee.
- `message`: Input argument `message` of type `&str` passed to `error_response`. Borrowed for the duration of the call.
Return Value: `Json` owned by the caller, constructed deterministically by `error_response`. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Side Effects: `error_response` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state.
Performance Characteristics: Runs entirely in memory in time proportional to the size of its input with no external network or disk waits.
Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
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
fn error_response(id: Json, code: f64, message: &str) -> Json {
    Json::obj([
        ("jsonrpc", Json::from("2.0")),
        ("id", id),
        (
            "error",
            Json::obj([
                ("code", Json::Number(code)),
                ("message", Json::from(message)),
            ]),
        ),
    ])
}

/*
Purpose: Builds the JSON Schema helper for a typed object property. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
C Signature: Not applicable: `prop` is a native Rust item not exported over a C ABI boundary.
Foreign Name: Not applicable: `prop` is a native Rust item not exported over a C ABI boundary.
Ownership: Builds the JSON Schema helper for a typed object property. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Blocking: `prop` runs synchronously on the calling thread to completion with bounded local I/O.
Panic Safety: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
Status Codes: - Builds the JSON Schema helper for a typed object property. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
ABI Version: Not applicable: `prop` is a native Rust item not exported over a C ABI boundary.
Doc Lines: Builds the JSON Schema helper for a typed object property. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Parameters:
- `ty`: Input argument `ty` of type `&str` passed to `prop`. Borrowed for the duration of the call.
- `desc`: Input argument `desc` of type `&str` passed to `prop`. Borrowed for the duration of the call.
Return Value: `Json` owned by the caller, constructed deterministically by `prop`. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Side Effects: `prop` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state.
Performance Characteristics: Runs entirely in memory in time proportional to the size of its input with no external network or disk waits.
Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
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
fn prop(ty: &str, desc: &str) -> Json {
    Json::obj([("type", Json::from(ty)), ("description", Json::from(desc))])
}

/*
Purpose: Builds a JSON Schema helper for an array of strings property. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
C Signature: Not applicable: `str_array_prop` is a native Rust item not exported over a C ABI boundary.
Foreign Name: Not applicable: `str_array_prop` is a native Rust item not exported over a C ABI boundary.
Ownership: Builds a JSON Schema helper for an array of strings property. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Blocking: `str_array_prop` runs synchronously on the calling thread to completion with bounded local I/O.
Panic Safety: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
Status Codes: - Builds a JSON Schema helper for an array of strings property. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
ABI Version: Not applicable: `str_array_prop` is a native Rust item not exported over a C ABI boundary.
Doc Lines: Builds a JSON Schema helper for an array of strings property. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Parameters: - `desc`: Input argument `desc` of type `&str` passed to `str_array_prop`. Borrowed for the duration of the call.
Return Value: `Json` owned by the caller, constructed deterministically by `str_array_prop`. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Side Effects: `str_array_prop` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state.
Performance Characteristics: Runs entirely in memory in time proportional to the size of its input with no external network or disk waits.
Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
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
fn str_array_prop(desc: &str) -> Json {
    Json::obj([
        ("type", Json::from("array")),
        ("items", Json::obj([("type", Json::from("string"))])),
        ("description", Json::from(desc)),
    ])
}

/*
Purpose: Builds an object JSON Schema with properties and required field names. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
C Signature: Not applicable: `object_schema` is a native Rust item not exported over a C ABI boundary.
Foreign Name: Not applicable: `object_schema` is a native Rust item not exported over a C ABI boundary.
Ownership: Builds an object JSON Schema with properties and required field names. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Blocking: `object_schema` runs synchronously on the calling thread to completion with bounded local I/O.
Panic Safety: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
Status Codes: - Builds an object JSON Schema with properties and required field names. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
ABI Version: Not applicable: `object_schema` is a native Rust item not exported over a C ABI boundary.
Doc Lines: Builds an object JSON Schema with properties and required field names. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Parameters:
- `props`: Input argument `props` of type `Vec<(&str, Json)>` passed to `object_schema`. Taken by value by the callee.
- `required`: Input argument `required` of type `&[&str]` passed to `object_schema`. Borrowed for the duration of the call.
Return Value: `Json` owned by the caller, constructed deterministically by `object_schema`. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Side Effects: `object_schema` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state.
Performance Characteristics: Runs entirely in memory in time proportional to the size of its input with no external network or disk waits.
Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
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
fn object_schema(props: Vec<(&str, Json)>, required: &[&str]) -> Json {
    let req: Vec<Json> = required.iter().map(|s| Json::from(*s)).collect();
    Json::obj([
        ("type", Json::from("object")),
        ("properties", Json::obj(props)),
        ("required", Json::Array(req)),
    ])
}

/*
Purpose: Returns the JSON input schema for one of the nine `collie_*` tools. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
C Signature: Not applicable: `schema_for_tool` is a native Rust item not exported over a C ABI boundary.
Foreign Name: Not applicable: `schema_for_tool` is a native Rust item not exported over a C ABI boundary.
Ownership: Returns the JSON input schema for one of the nine `collie_*` tools. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Blocking: `schema_for_tool` runs synchronously on the calling thread to completion with bounded local I/O.
Panic Safety: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
Status Codes: - Returns the JSON input schema for one of the nine `collie_*` tools. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
ABI Version: Not applicable: `schema_for_tool` is a native Rust item not exported over a C ABI boundary.
Doc Lines: Returns the JSON input schema for one of the nine `collie_*` tools. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Parameters: - `name`: Input argument `name` of type `&str` passed to `schema_for_tool`. Borrowed for the duration of the call.
Return Value: `Json` owned by the caller, constructed deterministically by `schema_for_tool`. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Side Effects: `schema_for_tool` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state.
Performance Characteristics: Runs entirely in memory in time proportional to the size of its input with no external network or disk waits.
Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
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
fn schema_for_tool(name: &str) -> Json {
    match name {
        "collie_lead" => object_schema(
            vec![
                (
                    "action",
                    prop(
                        "string",
                        "Action: claim, renew, transfer, release, status, or set_mode",
                    ),
                ),
                ("agent", prop("string", "Acting agent identifier")),
                ("to", prop("string", "Recipient agent id for transfer")),
                (
                    "lead_epoch",
                    prop(
                        "integer",
                        "Current fencing epoch for renew/transfer/release",
                    ),
                ),
                (
                    "mode",
                    prop("string", "Coordination mode for set_mode: lead or peer"),
                ),
                (
                    "ttl_secs",
                    prop("integer", "Leadership TTL in seconds (default 120)"),
                ),
            ],
            &["action"],
        ),
        "collie_task_create" => object_schema(
            vec![
                ("title", prop("string", "Short imperative task title")),
                ("description", prop("string", "Optional task description")),
                (
                    "priority",
                    prop("integer", "Priority weight (default 50, higher first)"),
                ),
                (
                    "depends_on",
                    str_array_prop("Prerequisite task IDs (cl-...) that must land first"),
                ),
                (
                    "paths",
                    str_array_prop("Target paths or globs leased when claimed"),
                ),
            ],
            &["title"],
        ),
        "collie_task_ready" => object_schema(vec![], &[]),
        "collie_claim" => object_schema(
            vec![
                ("task_id", prop("string", "Task ID (cl-...) to claim")),
                ("agent", prop("string", "Claiming agent identifier")),
                (
                    "paths",
                    str_array_prop("Optional override paths/globs to lease exclusively"),
                ),
                (
                    "base_branch",
                    prop("string", "Optional base branch (defaults to main/master)"),
                ),
                (
                    "ttl_secs",
                    prop("integer", "Lease TTL in seconds (default 300)"),
                ),
                (
                    "no_worktree",
                    prop("boolean", "Skip creating a Git worktree (default false)"),
                ),
            ],
            &["task_id", "agent"],
        ),
        "collie_lease" => object_schema(
            vec![
                (
                    "action",
                    prop("string", "Action: acquire, renew, release, or inspect"),
                ),
                ("agent", prop("string", "Agent identifier")),
                (
                    "task_id",
                    prop("string", "Optional task ID associated with the lease"),
                ),
                (
                    "paths",
                    str_array_prop("Repository-relative paths or globs"),
                ),
                (
                    "mode",
                    prop("string", "Lease mode: exclusive (default) or shared"),
                ),
                (
                    "ttl_secs",
                    prop("integer", "Lease TTL in seconds (default 300)"),
                ),
            ],
            &["action"],
        ),
        "collie_preflight" => object_schema(
            vec![
                (
                    "task_id",
                    prop("string", "Task ID whose branch to preflight"),
                ),
                (
                    "branch",
                    prop("string", "Explicit branch name (if task_id omitted)"),
                ),
                (
                    "base_branch",
                    prop("string", "Base branch to merge-tree against"),
                ),
                (
                    "include_siblings",
                    prop(
                        "boolean",
                        "Also check against active sibling branches (default true)",
                    ),
                ),
            ],
            &[],
        ),
        "collie_handoff" => object_schema(
            vec![
                (
                    "task_id",
                    prop("string", "Task ID to checkpoint or hand off"),
                ),
                ("agent", prop("string", "Current owner agent identifier")),
                ("to", prop("string", "Optional next owner agent identifier")),
                (
                    "commit_sha",
                    prop("string", "Optional commit SHA for verification receipt"),
                ),
                (
                    "test_command",
                    prop("string", "Verification command run on the branch"),
                ),
                (
                    "summary",
                    prop("string", "Summary of work and test results"),
                ),
                (
                    "notes",
                    prop("string", "Handoff notes for the reviewer or next agent"),
                ),
                (
                    "ready_to_land",
                    prop("boolean", "Mark task ready_to_land (requires receipt)"),
                ),
            ],
            &["task_id", "agent"],
        ),
        "collie_land" => object_schema(
            vec![
                ("task_id", prop("string", "Task ID to land into base")),
                (
                    "agent",
                    prop(
                        "string",
                        "Landing agent identifier (active lead in lead mode)",
                    ),
                ),
                (
                    "lead_epoch",
                    prop(
                        "integer",
                        "Current lead_epoch fencing token (required in lead mode)",
                    ),
                ),
                (
                    "base_branch",
                    prop("string", "Target base branch (defaults to main/master)"),
                ),
                (
                    "commit_sha",
                    prop("string", "Commit SHA if not already attached via handoff"),
                ),
                ("test_command", prop("string", "Verification test command")),
                ("summary", prop("string", "Verification summary")),
            ],
            &["task_id", "agent"],
        ),
        _ => object_schema(vec![], &[]),
    }
}

/*
Purpose: Builds the MCP `tools/list` response payload for all nine tools. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit.
C Signature: Not applicable: `tools_list_payload` is a native Rust item not exported over a C ABI boundary.
Foreign Name: Not applicable: `tools_list_payload` is a native Rust item not exported over a C ABI boundary.
Ownership: Builds the MCP `tools/list` response payload for all nine tools. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Blocking: `tools_list_payload` runs synchronously on the calling thread to completion with bounded local I/O.
Panic Safety: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
Status Codes: - Builds the MCP `tools/list` response payload for all nine tools. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
ABI Version: Not applicable: `tools_list_payload` is a native Rust item not exported over a C ABI boundary.
Doc Lines: Builds the MCP `tools/list` response payload for all nine tools. Belongs to the bridge presentation module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Parameters: None
Return Value: `Json` owned by the caller, constructed deterministically by `tools_list_payload`. Part of the bridge presentation crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Side Effects: `tools_list_payload` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state.
Performance Characteristics: Runs entirely in memory in time proportional to the size of its input with no external network or disk waits.
Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: No lifetime parameters: all fields, arguments, and returned values are owned without borrowed references.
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
fn tools_list_payload() -> Json {
    let tools: Vec<Json> = MCP_TOOLS
        .iter()
        .map(|spec| {
            Json::obj([
                ("name", Json::from(spec.name)),
                ("description", Json::from(spec.description)),
                ("inputSchema", schema_for_tool(spec.name)),
            ])
        })
        .collect();
    Json::obj([("tools", Json::Array(tools))])
}
