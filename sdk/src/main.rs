//! Entrypoint for the `collie` CLI and stdio MCP server binary.

use std::env;
use std::io::{self, BufReader};
use std::path::PathBuf;
use std::process::ExitCode;

use bridge_domain::{DiagnosticsPort, HostConfigPort, HostKind};
use collie::{CliApi, McpApi, build_coordinator, build_host_setup, help_text, parse_global_args};
use shared_api_domain::{CollieError, Json};

/*
Purpose: Implements `main` in the sdk module (top-level collie binary composition root wiring all bounded contexts). Belongs to the sdk root module (top-level collie binary composition root wiring all bounded contexts). Part of the sdk root crate implementing top-level collie binary composition root wiring all bounded contexts for parallel coding agents.
Parameters: None
Transformation Logic: Implements `main` in the sdk module (top-level collie binary composition root wiring all bounded contexts). Belongs to the sdk root module (top-level collie binary composition root wiring all bounded contexts).
Return Value: `ExitCode` owned by the caller, constructed deterministically by `main`. Part of the sdk root crate implementing top-level collie binary composition root wiring all bounded contexts for parallel coding agents.
Error Handling: `main` is infallible and has no failure path that returns an error; its typed signature guarantees completion without panicking. Part of the sdk root crate implementing top-level collie binary composition root wiring all bounded contexts for parallel coding agents.
Side Effects: Reads or updates the local SQLite WAL store at `<common-git-dir>/collie/state.db`. Reads bounded JSON-RPC lines from the input stream and writes flushed responses to the output stream. Reads local process environment variables or wall-clock time.
Thread Safety: Opens per-call SQLite WAL connections with a 5-second busy timeout set first, safe across threads and OS processes.
Usage Context: - Implements `main` in the sdk module (top-level collie binary composition root wiring all bounded contexts). Belongs to the sdk root module (top-level collie binary composition root wiring all bounded contexts).
Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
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
fn main() -> ExitCode {
    let raw_args: Vec<String> = env::args().skip(1).collect();
    if raw_args.is_empty()
        || raw_args
            .first()
            .is_some_and(|a| matches!(a.as_str(), "-h" | "--help" | "help"))
    {
        println!("{}", help_text());
        return ExitCode::SUCCESS;
    }
    if raw_args
        .first()
        .is_some_and(|a| matches!(a.as_str(), "-V" | "--version"))
    {
        println!("collie {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }

    let global = match parse_global_args(&raw_args) {
        Ok(g) => g,
        Err(err) => {
            eprintln!("{err}");
            return ExitCode::from(2);
        }
    };

    if global
        .rest
        .first()
        .is_some_and(|a| matches!(a.as_str(), "-h" | "--help" | "help"))
    {
        println!("{}", help_text());
        return ExitCode::SUCCESS;
    }
    if global
        .rest
        .first()
        .is_some_and(|a| matches!(a.as_str(), "-V" | "--version"))
    {
        println!("collie {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }

    let repo_dir = match global.repo_dir {
        Some(path) => PathBuf::from(path),
        None => match env::current_dir() {
            Ok(dir) => dir,
            Err(err) => {
                eprintln!("failed to determine current directory: {err}");
                return ExitCode::from(1);
            }
        },
    };

    let binary_path = env::current_exe()
        .ok()
        .and_then(|p| p.to_str().map(str::to_owned))
        .unwrap_or_else(|| "collie".to_owned());

    // `doctor` and `setup` work both inside and outside a Git repository.
    if let Some(cmd @ ("doctor" | "setup")) = global.rest.first().map(String::as_str) {
        let host_adapter = build_host_setup(repo_dir);
        let result = if cmd == "doctor" {
            let checks = host_adapter.run_checks();
            let all_ok = checks.iter().all(|c| c.ok);
            let items: Vec<Json> = checks.iter().map(|c| c.to_json()).collect();
            Ok(Json::obj([
                ("ok", Json::from(all_ok)),
                ("checks", Json::Array(items)),
            ]))
        } else {
            run_standalone_setup(&host_adapter, &global.rest[1..], &binary_path)
        };
        return print_outcome(result, global.pretty);
    }

    let service = match build_coordinator(repo_dir) {
        Ok(svc) => svc,
        Err(err) => return print_outcome(Err(err), global.pretty),
    };

    if global.rest.first().map(String::as_str) == Some("mcp") {
        let stdin = io::stdin();
        let stdout = io::stdout();
        let mcp = McpApi::new(&service);
        if let Err(err) = mcp.serve(BufReader::new(stdin.lock()), stdout.lock()) {
            eprintln!("mcp stdio error: {err}");
            return ExitCode::from(1);
        }
        return ExitCode::SUCCESS;
    }

    let cli = CliApi::new(&service, binary_path);
    print_outcome(cli.execute(&global.rest), global.pretty)
}

/*
Purpose: Prints a JSON result to stdout or structured error JSON to stderr. Belongs to the sdk root module (top-level collie binary composition root wiring all bounded contexts). Part of the sdk root crate implementing top-level collie binary composition root wiring all bounded contexts for parallel coding agents.
Parameters:
- `result`: Input argument `result` of type `Result<Json, CollieError>` passed to `print_outcome`. Taken by value by the callee.
- `pretty`: Input argument `pretty` of type `bool` passed to `print_outcome`. Taken by value by the callee.
Transformation Logic: Prints a JSON result to stdout or structured error JSON to stderr. Belongs to the sdk root module (top-level collie binary composition root wiring all bounded contexts).
Return Value: `ExitCode` owned by the caller, constructed deterministically by `print_outcome`. Part of the sdk root crate implementing top-level collie binary composition root wiring all bounded contexts for parallel coding agents.
Error Handling: `print_outcome` is infallible and has no failure path that returns an error; its typed signature guarantees completion without panicking. Part of the sdk root crate implementing top-level collie binary composition root wiring all bounded contexts for parallel coding agents.
Side Effects: Writes rendered JSON output to standard output (`println!`) on `Ok` or structured error JSON to standard error (`eprintln!`) on `Err`.
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
Usage Context: - Prints a JSON result to stdout or structured error JSON to stderr. Belongs to the sdk root module (top-level collie binary composition root wiring all bounded contexts).
Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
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
fn print_outcome(result: Result<Json, CollieError>, pretty: bool) -> ExitCode {
    match result {
        Ok(val) => {
            if pretty {
                println!("{}", val.to_pretty());
            } else {
                println!("{val}");
            }
            ExitCode::SUCCESS
        }
        Err(err) => {
            let out = Json::obj([
                ("error_code", Json::from(err.code.as_str())),
                ("message", Json::from(err.message.as_str())),
            ]);
            eprintln!("{out}");
            ExitCode::from(1)
        }
    }
}

/*
Purpose: Executes `collie setup --host <name> [--dry-run]` without requiring a Git repository. Belongs to the sdk root module (top-level collie binary composition root wiring all bounded contexts). Part of the sdk root crate implementing top-level collie binary composition root wiring all bounded contexts for parallel coding agents.
Parameters:
- `host_adapter`: Input argument `host_adapter` of type `&dyn HostConfigPort` passed to `run_standalone_setup`. Borrowed for the duration of the call.
- `args`: Input argument `args` of type `&[String]` passed to `run_standalone_setup`. Borrowed for the duration of the call.
- `binary_path`: Input argument `binary_path` of type `&str` passed to `run_standalone_setup`. Borrowed for the duration of the call.
Transformation Logic: Executes `collie setup --host <name> [--dry-run]` without requiring a Git repository. Belongs to the sdk root module (top-level collie binary composition root wiring all bounded contexts).
Return Value: `Result<Json, CollieError>` carrying `Ok` with the computed value when `run_standalone_setup` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `run_standalone_setup` refuses invalid input or encounters a storage or Git failure.
Side Effects: Delegates local agent host MCP configuration reads and writes through `HostConfigPort::configure_host` (unless `--dry-run` is set).
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
Usage Context: - Executes `collie setup --host <name> [--dry-run]` without requiring a Git repository. Belongs to the sdk root module (top-level collie binary composition root wiring all bounded contexts).
Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `run_standalone_setup` cannot complete.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
fn run_standalone_setup(
    host_adapter: &dyn HostConfigPort,
    args: &[String],
    binary_path: &str,
) -> Result<Json, CollieError> {
    let mut host_raw: Option<&str> = None;
    let mut dry_run = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--host" => {
                host_raw = Some(
                    args.get(i + 1)
                        .map(String::as_str)
                        .ok_or_else(|| CollieError::invalid("--host requires a host name"))?,
                );
                i += 2;
            }
            "--dry-run" => {
                dry_run = true;
                i += 1;
            }
            other => {
                return Err(CollieError::invalid(format!(
                    "unexpected setup option '{other}'"
                )));
            }
        }
    }
    let host_name = host_raw.ok_or_else(|| {
        CollieError::invalid("setup requires --host <claude|codex|cursor|agy|dsh|gemini|all>")
    })?;
    if host_name.eq_ignore_ascii_case("all") {
        let mut items = Vec::new();
        for host in HostKind::ALL {
            items.push(
                host_adapter
                    .configure_host(host, binary_path, dry_run)?
                    .to_json(),
            );
        }
        return Ok(Json::obj([("configured", Json::Array(items))]));
    }
    let host = HostKind::parse(host_name)?;
    Ok(host_adapter
        .configure_host(host, binary_path, dry_run)?
        .to_json())
}
