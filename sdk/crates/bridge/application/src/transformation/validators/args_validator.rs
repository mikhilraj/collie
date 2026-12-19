//! Strict JSON argument extraction and validation helpers for the nine MCP tools.

use shared_api_domain::{
    AgentId, CollieError, CoordinationMode, Json, LeadAction, LeaseAction, LeaseMode, TaskId,
};

/*
Purpose: Reads a required non-empty string field from a JSON arguments object. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Parameters:
- `args`: Input argument `args` of type `&'a Json` passed to `req_str`. Borrowed for the duration of the call.
- `key`: Input argument `key` of type `&str` passed to `req_str`. Borrowed for the duration of the call.
Transformation Logic: Reads a required non-empty string field from a JSON arguments object. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Return Value: `Result<&'a str, CollieError>` carrying `Ok` with the computed value when `req_str` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `req_str` refuses invalid input or encounters a storage or Git failure.
Side Effects: `req_str` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state.
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
Usage Context: - Reads a required non-empty string field from a JSON arguments object. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: Declares explicit lifetime parameter(s) `'a` tying borrowed fields or returned references to the referenced source.
Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `req_str` cannot complete.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub fn req_str<'a>(args: &'a Json, key: &str) -> Result<&'a str, CollieError> {
    let val = args
        .get(key)
        .and_then(Json::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| CollieError::invalid(format!("missing required string field '{key}'")))?;
    Ok(val)
}

/*
Purpose: Reads an optional non-empty string field from a JSON arguments object. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Parameters:
- `args`: Input argument `args` of type `&'a Json` passed to `opt_str`. Borrowed for the duration of the call.
- `key`: Input argument `key` of type `&str` passed to `opt_str`. Borrowed for the duration of the call.
Transformation Logic: Reads an optional non-empty string field from a JSON arguments object. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Return Value: `Option<&'a str>` returning `Some` with the resolved value when present, or `None` when no matching entry exists. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Error Handling: None is returned when `opt_str` finds no matching item; this function has no failure path and never returns an error.
Side Effects: `opt_str` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state.
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
Usage Context: - Reads an optional non-empty string field from a JSON arguments object. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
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
pub fn opt_str<'a>(args: &'a Json, key: &str) -> Option<&'a str> {
    args.get(key)
        .and_then(Json::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
}

/*
Purpose: Reads an optional boolean field from a JSON arguments object. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Parameters:
- `args`: Input argument `args` of type `&Json` passed to `opt_bool`. Borrowed for the duration of the call.
- `key`: Input argument `key` of type `&str` passed to `opt_bool`. Borrowed for the duration of the call.
- `default`: Input argument `default` of type `bool` passed to `opt_bool`. Taken by value by the callee.
Transformation Logic: Reads an optional boolean field from a JSON arguments object. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Return Value: `bool` owned by the caller, constructed deterministically by `opt_bool`. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Error Handling: `opt_bool` is infallible and has no failure path that returns an error; its typed signature guarantees completion without panicking. Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Side Effects: `opt_bool` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state.
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
Usage Context: - Reads an optional boolean field from a JSON arguments object. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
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
pub fn opt_bool(args: &Json, key: &str, default: bool) -> bool {
    args.get(key).and_then(Json::as_bool).unwrap_or(default)
}

/*
Purpose: Reads an optional `u64` field from a JSON arguments object. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Parameters:
- `args`: Input argument `args` of type `&Json` passed to `opt_u64`. Borrowed for the duration of the call.
- `key`: Input argument `key` of type `&str` passed to `opt_u64`. Borrowed for the duration of the call.
Transformation Logic: Reads an optional `u64` field from a JSON arguments object. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Return Value: `Result<Option<u64>, CollieError>` carrying `Ok` with the computed value when `opt_u64` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `opt_u64` refuses invalid input or encounters a storage or Git failure.
Side Effects: `opt_u64` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state.
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
Usage Context: - Reads an optional `u64` field from a JSON arguments object. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `opt_u64` cannot complete.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub fn opt_u64(args: &Json, key: &str) -> Result<Option<u64>, CollieError> {
    let Some(val) = args.get(key) else {
        return Ok(None);
    };
    if val.is_null() {
        return Ok(None);
    }
    val.as_u64().map(Some).ok_or_else(|| {
        CollieError::invalid(format!("field '{key}' must be a non-negative integer"))
    })
}

/*
Purpose: Reads an optional array of non-empty strings from a JSON arguments object. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Parameters:
- `args`: Input argument `args` of type `&Json` passed to `opt_string_list`. Borrowed for the duration of the call.
- `key`: Input argument `key` of type `&str` passed to `opt_string_list`. Borrowed for the duration of the call.
Transformation Logic: Reads an optional array of non-empty strings from a JSON arguments object. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Return Value: `Result<Vec<String>, CollieError>` carrying `Ok` with the computed value when `opt_string_list` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `opt_string_list` refuses invalid input or encounters a storage or Git failure.
Side Effects: `opt_string_list` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state.
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
Usage Context: - Reads an optional array of non-empty strings from a JSON arguments object. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `opt_string_list` cannot complete.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub fn opt_string_list(args: &Json, key: &str) -> Result<Vec<String>, CollieError> {
    let Some(val) = args.get(key) else {
        return Ok(Vec::new());
    };
    if val.is_null() {
        return Ok(Vec::new());
    }
    let arr = val.as_array().ok_or_else(|| {
        CollieError::invalid(format!("field '{key}' must be an array of strings"))
    })?;
    let mut out = Vec::with_capacity(arr.len());
    for item in arr {
        let s = item
            .as_str()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| {
                CollieError::invalid(format!("every entry in '{key}' must be a non-empty string"))
            })?;
        out.push(s.to_owned());
    }
    Ok(out)
}

/*
Purpose: Parses a required `AgentId` field. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Parameters:
- `args`: Input argument `args` of type `&Json` passed to `req_agent`. Borrowed for the duration of the call.
- `key`: Input argument `key` of type `&str` passed to `req_agent`. Borrowed for the duration of the call.
Transformation Logic: Parses a required `AgentId` field. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Return Value: `Result<AgentId, CollieError>` carrying `Ok` with the computed value when `req_agent` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `req_agent` refuses invalid input or encounters a storage or Git failure.
Side Effects: `req_agent` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state.
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
Usage Context: - Parses a required `AgentId` field. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `req_agent` cannot complete.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub fn req_agent(args: &Json, key: &str) -> Result<AgentId, CollieError> {
    AgentId::parse(req_str(args, key)?)
}

/*
Purpose: Parses an optional `AgentId` field. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Parameters:
- `args`: Input argument `args` of type `&Json` passed to `opt_agent`. Borrowed for the duration of the call.
- `key`: Input argument `key` of type `&str` passed to `opt_agent`. Borrowed for the duration of the call.
Transformation Logic: Parses an optional `AgentId` field. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Return Value: `Result<Option<AgentId>, CollieError>` carrying `Ok` with the computed value when `opt_agent` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `opt_agent` refuses invalid input or encounters a storage or Git failure.
Side Effects: `opt_agent` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state.
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
Usage Context: - Parses an optional `AgentId` field. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `opt_agent` cannot complete.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub fn opt_agent(args: &Json, key: &str) -> Result<Option<AgentId>, CollieError> {
    match opt_str(args, key) {
        Some(raw) => AgentId::parse(raw).map(Some),
        None => Ok(None),
    }
}

/*
Purpose: Parses a required `TaskId` field. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Parameters:
- `args`: Input argument `args` of type `&Json` passed to `req_task_id`. Borrowed for the duration of the call.
- `key`: Input argument `key` of type `&str` passed to `req_task_id`. Borrowed for the duration of the call.
Transformation Logic: Parses a required `TaskId` field. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Return Value: `Result<TaskId, CollieError>` carrying `Ok` with the computed value when `req_task_id` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `req_task_id` refuses invalid input or encounters a storage or Git failure.
Side Effects: `req_task_id` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state.
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
Usage Context: - Parses a required `TaskId` field. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `req_task_id` cannot complete.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub fn req_task_id(args: &Json, key: &str) -> Result<TaskId, CollieError> {
    TaskId::parse(req_str(args, key)?)
}

/*
Purpose: Parses an optional `TaskId` field. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Parameters:
- `args`: Input argument `args` of type `&Json` passed to `opt_task_id`. Borrowed for the duration of the call.
- `key`: Input argument `key` of type `&str` passed to `opt_task_id`. Borrowed for the duration of the call.
Transformation Logic: Parses an optional `TaskId` field. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Return Value: `Result<Option<TaskId>, CollieError>` carrying `Ok` with the computed value when `opt_task_id` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `opt_task_id` refuses invalid input or encounters a storage or Git failure.
Side Effects: `opt_task_id` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state.
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
Usage Context: - Parses an optional `TaskId` field. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `opt_task_id` cannot complete.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub fn opt_task_id(args: &Json, key: &str) -> Result<Option<TaskId>, CollieError> {
    match opt_str(args, key) {
        Some(raw) => TaskId::parse(raw).map(Some),
        None => Ok(None),
    }
}

/*
Purpose: Parses a `LeadAction` field (defaults to `Status` if omitted). Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Parameters: - `args`: Input argument `args` of type `&Json` passed to `parse_lead_action`. Borrowed for the duration of the call.
Transformation Logic: Parses a `LeadAction` field (defaults to `Status` if omitted). Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Return Value: `Result<LeadAction, CollieError>` carrying `Ok` with the computed value when `parse_lead_action` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `parse_lead_action` refuses invalid input or encounters a storage or Git failure.
Side Effects: `parse_lead_action` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state.
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
Usage Context: - Parses a `LeadAction` field (defaults to `Status` if omitted). Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `parse_lead_action` cannot complete.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub fn parse_lead_action(args: &Json) -> Result<LeadAction, CollieError> {
    let raw = opt_str(args, "action").unwrap_or("status");
    LeadAction::parse(raw).ok_or_else(|| {
        CollieError::invalid(format!(
            "unknown lead action '{raw}'; expected claim, renew, transfer, release, status, or set_mode"
        ))
    })
}

/*
Purpose: Parses a `LeaseAction` field (defaults to `Inspect` if omitted). Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Parameters: - `args`: Input argument `args` of type `&Json` passed to `parse_lease_action`. Borrowed for the duration of the call.
Transformation Logic: Parses a `LeaseAction` field (defaults to `Inspect` if omitted). Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Return Value: `Result<LeaseAction, CollieError>` carrying `Ok` with the computed value when `parse_lease_action` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `parse_lease_action` refuses invalid input or encounters a storage or Git failure.
Side Effects: `parse_lease_action` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state.
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
Usage Context: - Parses a `LeaseAction` field (defaults to `Inspect` if omitted). Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `parse_lease_action` cannot complete.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub fn parse_lease_action(args: &Json) -> Result<LeaseAction, CollieError> {
    let raw = opt_str(args, "action").unwrap_or("inspect");
    LeaseAction::parse(raw).ok_or_else(|| {
        CollieError::invalid(format!(
            "unknown lease action '{raw}'; expected acquire, renew, release, or inspect"
        ))
    })
}

/*
Purpose: Parses a `LeaseMode` field (defaults to `Exclusive`). Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Parameters: - `args`: Input argument `args` of type `&Json` passed to `parse_lease_mode`. Borrowed for the duration of the call.
Transformation Logic: Parses a `LeaseMode` field (defaults to `Exclusive`). Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Return Value: `Result<LeaseMode, CollieError>` carrying `Ok` with the computed value when `parse_lease_mode` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `parse_lease_mode` refuses invalid input or encounters a storage or Git failure.
Side Effects: `parse_lease_mode` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state.
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
Usage Context: - Parses a `LeaseMode` field (defaults to `Exclusive`). Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `parse_lease_mode` cannot complete.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub fn parse_lease_mode(args: &Json) -> Result<LeaseMode, CollieError> {
    let raw = opt_str(args, "mode").unwrap_or("exclusive");
    LeaseMode::parse(raw).ok_or_else(|| {
        CollieError::invalid(format!(
            "unknown lease mode '{raw}'; expected exclusive or shared"
        ))
    })
}

/*
Purpose: Parses an optional `CoordinationMode` field. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Parameters: - `args`: Input argument `args` of type `&Json` passed to `parse_coordination_mode`. Borrowed for the duration of the call.
Transformation Logic: Parses an optional `CoordinationMode` field. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server). Part of the bridge application crate implementing unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server for parallel coding agents.
Return Value: `Result<Option<CoordinationMode>, CollieError>` carrying `Ok` with the computed value when `parse_coordination_mode` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
Error Handling: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) with a stable machine-readable error code and explanation whenever `parse_coordination_mode` refuses invalid input or encounters a storage or Git failure.
Side Effects: `parse_coordination_mode` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state.
Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
Usage Context: - Parses an optional `CoordinationMode` field. Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Panics: Contains zero panic paths: workspace clippy lints deny `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, and `unreachable` across all non-test code.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `parse_coordination_mode` cannot complete.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub fn parse_coordination_mode(args: &Json) -> Result<Option<CoordinationMode>, CollieError> {
    let Some(raw) = opt_str(args, "mode") else {
        return Ok(None);
    };
    CoordinationMode::parse(raw).map(Some).ok_or_else(|| {
        CollieError::invalid(format!(
            "unknown coordination mode '{raw}'; expected lead or peer"
        ))
    })
}
