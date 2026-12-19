//! Pure DAG validation: missing-dep rejection, cycle detection, and readiness checks.

use std::collections::{BTreeMap, BTreeSet};

use shared_api_domain::{CollieError, ErrorCode, TaskId};

use crate::models::entities::Task;

/*
Purpose: Verifies every prerequisite exists and adding `new_id -> depends_on` creates no cycle. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks domain crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
Business Rules Applied: - Verifies every prerequisite exists and adding `new_id -> depends_on` creates no cycle. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Validation Steps: `validate_dependencies` validates caller-supplied inputs and rejects malformed, out-of-range, or unsafe values with a structured `CollieError`. Part of the tasks domain crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
Parameters:
- `new_id`: Input argument `new_id` of type `&TaskId` passed to `validate_dependencies`. Borrowed for the duration of the call.
- `depends_on`: Input argument `depends_on` of type `&[TaskId]` passed to `validate_dependencies`. Borrowed for the duration of the call.
- `existing`: Input argument `existing` of type `&[Task]` passed to `validate_dependencies`. Borrowed for the duration of the call.
Returns: `Result<(), CollieError>` carrying `Ok` with the computed value when `validate_dependencies` succeeds, or `Err` with a structured error code and message when validation, storage, or Git execution fails.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: No named lifetime parameters on the return value: borrowed arguments are read only during the call and never retained.
Errors: Returns `Err` carrying a typed `CollieError` (or `std::io::Error`) whenever `validate_dependencies` cannot complete.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub fn validate_dependencies(
    new_id: &TaskId,
    depends_on: &[TaskId],
    existing: &[Task],
) -> Result<(), CollieError> {
    let by_id: BTreeMap<&str, &Task> = existing.iter().map(|t| (t.id.as_str(), t)).collect();
    for dep in depends_on {
        if dep == new_id {
            return Err(CollieError::new(
                ErrorCode::CycleDetected,
                format!("task '{}' cannot depend on itself", new_id.as_str()),
            ));
        }
        if !by_id.contains_key(dep.as_str()) {
            return Err(CollieError::new(
                ErrorCode::TaskNotFound,
                format!("dependency task '{}' does not exist", dep.as_str()),
            ));
        }
    }
    // Check if `new_id` is reachable from any requested dependency (relevant on edits/re-links).
    let mut visited = BTreeSet::new();
    let mut stack: Vec<&str> = depends_on.iter().map(TaskId::as_str).collect();
    while let Some(curr) = stack.pop() {
        if curr == new_id.as_str() {
            return Err(CollieError::new(
                ErrorCode::CycleDetected,
                format!(
                    "dependency edge introduces a cycle involving '{}'",
                    new_id.as_str()
                ),
            ));
        }
        if visited.insert(curr)
            && let Some(task) = by_id.get(curr)
        {
            for next in &task.depends_on {
                stack.push(next.as_str());
            }
        }
    }
    Ok(())
}

/*
Purpose: Returns the list of unmet prerequisite task IDs blocking `task`. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks domain crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
Business Rules Applied: - Returns the list of unmet prerequisite task IDs blocking `task`. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Validation Steps: `unmet_dependencies` is infallible and relies on Rust's static parameter types; it has no failure path that returns an error. Part of the tasks domain crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
Parameters:
- `task`: Input argument `task` of type `&Task` passed to `unmet_dependencies`. Borrowed for the duration of the call.
- `by_id`: Input argument `by_id` of type `&BTreeMap<String, Task>` passed to `unmet_dependencies`. Borrowed for the duration of the call.
Returns: `Vec<TaskId>` owned by the caller, constructed deterministically by `unmet_dependencies`. Part of the tasks domain crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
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
pub fn unmet_dependencies(task: &Task, by_id: &BTreeMap<String, Task>) -> Vec<TaskId> {
    task.depends_on
        .iter()
        .filter(|dep| {
            by_id
                .get(dep.as_str())
                .is_none_or(|t| !t.state.unblocks_dependents())
        })
        .cloned()
        .collect()
}

/*
Purpose: Reports whether `task` is in a claimable state and every prerequisite has landed. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence). Part of the tasks domain crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
Business Rules Applied: - Reports whether `task` is in a claimable state and every prerequisite has landed. Belongs to the tasks domain module (dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence).
Validation Steps: `is_ready` is infallible and relies on Rust's static parameter types; it has no failure path that returns an error. Part of the tasks domain crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
Parameters:
- `task`: Input argument `task` of type `&Task` passed to `is_ready`. Borrowed for the duration of the call.
- `by_id`: Input argument `by_id` of type `&BTreeMap<String, Task>` passed to `is_ready`. Borrowed for the duration of the call.
Returns: `bool` owned by the caller, constructed deterministically by `is_ready`. Part of the tasks domain crate implementing dependency-aware task DAG, cycle validation, atomic claims, and SQLite persistence for parallel coding agents.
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
pub fn is_ready(task: &Task, by_id: &BTreeMap<String, Task>) -> bool {
    task.state.is_claimable() && unmet_dependencies(task, by_id).is_empty()
}
