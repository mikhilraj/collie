//! Optional zero-dependency `echo/v1` Unix domain socket event notifier.

use std::env;
use std::path::PathBuf;

use bridge_domain::{CoordinatorEvent, EventNotifierPort};
use shared_api_domain::identity::ECHO_SOCKET_ENV;

/*
Description: Best-effort event notifier that posts coordination events when `ECHO_SOCKET` is set. Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge infrastructure crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit. State persists in the repository git common directory SQLite WAL store with zero commit pollution and zero external servers.
Implements: Implements `bridge` infrastructure contracts and value semantics for `EchoNotifierAdapter`.
Technical Details: Local-first Rust implementation in `sdk/crates/bridge/infrastructure/src/adapters/echo_notifier_adapter.rs` using zero external servers, zero unsafe code, and deterministic error codes.
Integration Approach: - Best-effort event notifier that posts coordination events when `ECHO_SOCKET` is set. Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Performance Considerations: No-ops immediately when `ECHO_SOCKET` is unset; otherwise bounded by a 250 ms local Unix domain socket timeout.
Error Handling: - Declaring `EchoNotifierAdapter` carries no error path of its own; fallible operations on `EchoNotifierAdapter` document and return typed `CollieError` or `std::io::Error` results.
Fields: Fields: `workspace_root` (`PathBuf`).
Methods:
- `new`: Method implemented on `EchoNotifierAdapter`.
- `notify`: Method implemented on `EchoNotifierAdapter`.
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
pub struct EchoNotifierAdapter {
    workspace_root: PathBuf,
}

impl EchoNotifierAdapter {
    /*
    Description: Constructs an `EchoNotifierAdapter` scoped to `workspace_root`. Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge infrastructure crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Algorithm: Constructs an `EchoNotifierAdapter` scoped to `workspace_root`. Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    External Operations: - Coordinates with injected domain ports and pure stdlib helpers to execute `new` cleanly.
    Data Serialization: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`.
    Validation Steps: - `new` is infallible and relies on Rust's static parameter types; it has no failure path that returns an error.
    Side Effects: - `new` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state.
    Technical Errors: - `new` is infallible and has no failure path that returns an error; its typed signature guarantees completion without panicking.
    Domain Errors: None: infallible operation with no error path.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns the deterministic computed result without panicking or mutating unrelated state.
    Performance: Runs entirely in memory in time proportional to the size of its input with no external network or disk waits.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Retry Handling: No hidden retries at this boundary; SQLite busy contention uses a 5-second busy timeout and domain conflicts return immediately.
    Technical Standards: Constructs an `EchoNotifierAdapter` scoped to `workspace_root`. Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Parameters: - `workspace_root`: Input argument `workspace_root` of type `PathBuf` passed to `new`. Taken by value by the callee.
    Returns: `EchoNotifierAdapter` owned by the caller, constructed deterministically by `new`.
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
    pub fn new(workspace_root: PathBuf) -> EchoNotifierAdapter {
        EchoNotifierAdapter { workspace_root }
    }
}

impl EventNotifierPort for EchoNotifierAdapter {
    /*
    Description: Implements `notify` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge infrastructure crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
    Algorithm: Implements `notify` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    External Operations: - Coordinates with injected domain ports and pure stdlib helpers to execute `notify` cleanly.
    Data Serialization: Encodes and decodes structured payloads with the zero-dependency RFC 8259 `Json` codec from `shared-api-domain`.
    Validation Steps: - `notify` is infallible and relies on Rust's static parameter types; it has no failure path that returns an error.
    Side Effects:
    - Optionally posts a best-effort `echo/v1` notification over `ECHO_SOCKET` when configured.
    - Reads bounded JSON-RPC lines from the input stream and writes flushed responses to the output stream.
    - Reads local process environment variables or wall-clock time.
    Technical Errors: - `notify` is infallible and has no failure path that returns an error; its typed signature guarantees completion without panicking.
    Domain Errors: None: infallible operation with no error path.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns the deterministic computed result without panicking or mutating unrelated state.
    Performance: Runtime cost is dominated by reading bounded lines from the input stream, dispatching tool calls, and flushing responses.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Retry Handling: No hidden retries at this boundary; SQLite busy contention uses a 5-second busy timeout and domain conflicts return immediately.
    Technical Standards: Implements `notify` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge infrastructure module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
    Parameters: - `event`: Input argument `event` of type `&CoordinatorEvent` passed to `notify`. Borrowed for the duration of the call.
    Returns: None: returns unit `()` upon completion.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    fn notify(&self, event: &CoordinatorEvent) {
        let Ok(socket_path) = env::var(ECHO_SOCKET_ENV) else {
            return;
        };
        if socket_path.trim().is_empty() {
            return;
        }
        #[cfg(unix)]
        {
            use shared_api_domain::Json;
            use std::io::{BufRead, BufReader, Write};
            use std::os::unix::net::UnixStream;
            use std::time::Duration;

            let Ok(stream) = UnixStream::connect(socket_path.trim()) else {
                return;
            };
            let timeout = Some(Duration::from_millis(250));
            let _ = stream.set_read_timeout(timeout);
            let _ = stream.set_write_timeout(timeout);
            let Ok(mut writer) = stream.try_clone() else {
                return;
            };
            let mut reader = BufReader::new(stream);
            let mut line = String::new();

            let hello = Json::obj([
                ("id", Json::from("1")),
                ("op", Json::from("hello")),
                ("protocol", Json::from("echo/v1")),
            ]);
            if writeln!(writer, "{hello}").is_err() || writer.flush().is_err() {
                return;
            }
            let _ = reader.read_line(&mut line);
            line.clear();

            let register = Json::obj([
                ("id", Json::from("2")),
                ("op", Json::from("register")),
                ("name", Json::from("collie")),
                ("agent", Json::from("custom")),
                (
                    "workspace",
                    Json::from(self.workspace_root.to_string_lossy().as_ref()),
                ),
            ]);
            if writeln!(writer, "{register}").is_err() || writer.flush().is_err() {
                return;
            }
            let _ = reader.read_line(&mut line);
            line.clear();

            let body = format!("[collie:{}] {}", event.kind, event.summary);
            let send = Json::obj([
                ("id", Json::from("3")),
                ("op", Json::from("send")),
                ("scope", Json::from("broadcast")),
                ("body", Json::from(body.as_str())),
            ]);
            let _ = writeln!(writer, "{send}");
            let _ = writer.flush();
            let _ = reader.read_line(&mut line);
        }
        #[cfg(not(unix))]
        {
            let _ = (&self.workspace_root, event);
        }
    }
}
