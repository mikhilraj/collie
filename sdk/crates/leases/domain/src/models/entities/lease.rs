//! Lease, conflict, and leadership fencing entities for collie.

use shared_api_domain::{AgentId, CoordinationMode, Json, LeaseMode, TaskId};

/*
Purpose: An active or expired path/glob TTL lease held by an agent. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit. State persists in the repository git common directory SQLite WAL store with zero commit pollution and zero external servers.
Identity: An active or expired path/glob TTL lease held by an agent. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Belongs To: An active or expired path/glob TTL lease held by an agent. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Business Rules: - An active or expired path/glob TTL lease held by an agent. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Invariants: - An active or expired path/glob TTL lease held by an agent. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Lifecycle: An active or expired path/glob TTL lease held by an agent. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Fields: Fields: `id` (`String`); `agent_id` (`AgentId`); `task_id` (`Option<TaskId>`); `pattern` (`String`); `mode` (`LeaseMode`); `acquired_ms` (`u64`); `expires_ms` (`u64`). Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
Methods:
- `is_active`: Method implemented on `Lease`.
- `remaining_secs`: Method implemented on `Lease`.
- `to_json`: Method implemented on `Lease`.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: No lifetime parameters: all fields, arguments, and returned values are owned without borrowed references.
Implements: Implements `leases` domain contracts and value semantics for `Lease`.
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
pub struct Lease {
    pub id: String,
    pub agent_id: AgentId,
    pub task_id: Option<TaskId>,
    pub pattern: String,
    pub mode: LeaseMode,
    pub acquired_ms: u64,
    pub expires_ms: u64,
}

impl Lease {
    /*
    Purpose: Reports whether this lease is still live at `now_ms`. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Algorithm: Reports whether this lease is still live at `now_ms`. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Business Rules Applied: - Reports whether this lease is still live at `now_ms`. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Validation Steps: - `is_active` is infallible and relies on Rust's static parameter types; it has no failure path that returns an error.
    Side Effects: - `is_active` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state.
    Domain Errors: None: infallible operation with no error path.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns the deterministic computed result without panicking or mutating unrelated state.
    Performance: Runs entirely in memory in time proportional to the size of its input with no external network or disk waits.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Business Impact: Reports whether this lease is still live at `now_ms`. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Parameters: - `now_ms`: Input argument `now_ms` of type `u64` passed to `is_active`. Taken by value by the callee.
    Returns: `bool` owned by the caller, constructed deterministically by `is_active`.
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
    pub fn is_active(&self, now_ms: u64) -> bool {
        self.expires_ms > now_ms
    }

    /*
    Purpose: Remaining time-to-live in seconds at `now_ms` (0 if expired). Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Algorithm: Remaining time-to-live in seconds at `now_ms` (0 if expired). Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Business Rules Applied: - Remaining time-to-live in seconds at `now_ms` (0 if expired). Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Validation Steps: - `remaining_secs` is infallible and relies on Rust's static parameter types; it has no failure path that returns an error.
    Side Effects: - `remaining_secs` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state.
    Domain Errors: None: infallible operation with no error path.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns the deterministic computed result without panicking or mutating unrelated state.
    Performance: Runs entirely in memory in time proportional to the size of its input with no external network or disk waits.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Business Impact: Remaining time-to-live in seconds at `now_ms` (0 if expired). Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Parameters: - `now_ms`: Input argument `now_ms` of type `u64` passed to `remaining_secs`. Taken by value by the callee.
    Returns: `u64` owned by the caller, constructed deterministically by `remaining_secs`.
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
    pub fn remaining_secs(&self, now_ms: u64) -> u64 {
        self.expires_ms.saturating_sub(now_ms) / 1000
    }

    /*
    Purpose: Serializes this lease into a `Json` object with remaining TTL seconds. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Algorithm: Serializes this lease into a `Json` object with remaining TTL seconds. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Business Rules Applied: - Serializes this lease into a `Json` object with remaining TTL seconds. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Validation Steps: - `to_json` is infallible and relies on Rust's static parameter types; it has no failure path that returns an error.
    Side Effects: - `to_json` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state.
    Domain Errors: None: infallible operation with no error path.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns the deterministic computed result without panicking or mutating unrelated state.
    Performance: Runs entirely in memory in time proportional to the size of its input with no external network or disk waits.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Business Impact: Serializes this lease into a `Json` object with remaining TTL seconds. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Parameters: - `now_ms`: Input argument `now_ms` of type `u64` passed to `to_json`. Taken by value by the callee.
    Returns: `Json` owned by the caller, constructed deterministically by `to_json`.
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
    pub fn to_json(&self, now_ms: u64) -> Json {
        let task = match &self.task_id {
            Some(id) => Json::from(id.as_str()),
            None => Json::Null,
        };
        Json::obj([
            ("id", Json::from(self.id.as_str())),
            ("agent_id", Json::from(self.agent_id.as_str())),
            ("task_id", task),
            ("pattern", Json::from(self.pattern.as_str())),
            ("mode", Json::from(self.mode.as_str())),
            ("acquired_ms", Json::from(self.acquired_ms)),
            ("expires_ms", Json::from(self.expires_ms)),
            ("remaining_secs", Json::from(self.remaining_secs(now_ms))),
        ])
    }
}

/*
Purpose: Describes a collision between a requested path/glob lease and an active lease. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit. State persists in the repository git common directory SQLite WAL store with zero commit pollution and zero external servers.
Identity: Describes a collision between a requested path/glob lease and an active lease. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Belongs To: Describes a collision between a requested path/glob lease and an active lease. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Business Rules: - Describes a collision between a requested path/glob lease and an active lease. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Invariants: - Describes a collision between a requested path/glob lease and an active lease. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Lifecycle: Describes a collision between a requested path/glob lease and an active lease. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Fields: Fields: `requested_pattern` (`String`); `held_lease` (`Lease`). Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
Methods: - `to_json`: Method implemented on `LeaseConflict`.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: No lifetime parameters: all fields, arguments, and returned values are owned without borrowed references.
Implements: Implements `leases` domain contracts and value semantics for `LeaseConflict`.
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
pub struct LeaseConflict {
    pub requested_pattern: String,
    pub held_lease: Lease,
}

impl LeaseConflict {
    /*
    Purpose: Serializes this conflict into a `Json` object. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Algorithm: Serializes this conflict into a `Json` object. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Business Rules Applied: - Serializes this conflict into a `Json` object. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Validation Steps: - `to_json` is infallible and relies on Rust's static parameter types; it has no failure path that returns an error.
    Side Effects: - `to_json` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state.
    Domain Errors: None: infallible operation with no error path.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns the deterministic computed result without panicking or mutating unrelated state.
    Performance: Runs entirely in memory in time proportional to the size of its input with no external network or disk waits.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Business Impact: Serializes this conflict into a `Json` object. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Parameters: - `now_ms`: Input argument `now_ms` of type `u64` passed to `to_json`. Taken by value by the callee.
    Returns: `Json` owned by the caller, constructed deterministically by `to_json`.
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
    pub fn to_json(&self, now_ms: u64) -> Json {
        Json::obj([
            (
                "requested_pattern",
                Json::from(self.requested_pattern.as_str()),
            ),
            ("held_by", Json::from(self.held_lease.agent_id.as_str())),
            ("held_pattern", Json::from(self.held_lease.pattern.as_str())),
            ("held_mode", Json::from(self.held_lease.mode.as_str())),
            (
                "remaining_secs",
                Json::from(self.held_lease.remaining_secs(now_ms)),
            ),
        ])
    }
}

/*
Purpose: Coordination mode and lease-backed leadership state with monotonic `lead_epoch` fencing. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents. All inputs are validated against strict domain types and local repository boundaries before state changes commit. State persists in the repository git common directory SQLite WAL store with zero commit pollution and zero external servers.
Identity: Coordination mode and lease-backed leadership state with monotonic `lead_epoch` fencing. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Belongs To: Coordination mode and lease-backed leadership state with monotonic `lead_epoch` fencing. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Business Rules: - Coordination mode and lease-backed leadership state with monotonic `lead_epoch` fencing. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Invariants: - Coordination mode and lease-backed leadership state with monotonic `lead_epoch` fencing. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Lifecycle: Coordination mode and lease-backed leadership state with monotonic `lead_epoch` fencing. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
Fields: Fields: `mode` (`CoordinationMode`); `lead_agent` (`Option<AgentId>`); `lead_epoch` (`u64`); `acquired_ms` (`u64`); `expires_ms` (`u64`). Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
Methods:
- `initial`: Method implemented on `LeadState`.
- `active_lead`: Method implemented on `LeadState`.
- `remaining_secs`: Method implemented on `LeadState`.
- `to_json`: Method implemented on `LeadState`.
Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
Lifetimes: No lifetime parameters: all fields, arguments, and returned values are owned without borrowed references.
Implements: Implements `leases` domain contracts and value semantics for `LeadState`.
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
pub struct LeadState {
    pub mode: CoordinationMode,
    pub lead_agent: Option<AgentId>,
    pub lead_epoch: u64,
    pub acquired_ms: u64,
    pub expires_ms: u64,
}

impl LeadState {
    /*
    Purpose: Returns the default initial leadership state (`lead` mode, epoch 0, no active lead). Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Algorithm: Returns the default initial leadership state (`lead` mode, epoch 0, no active lead). Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Business Rules Applied: - Returns the default initial leadership state (`lead` mode, epoch 0, no active lead). Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Validation Steps: - `initial` is infallible and relies on Rust's static parameter types; it has no failure path that returns an error.
    Side Effects: - `initial` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state.
    Domain Errors: None: infallible operation with no error path.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns the deterministic computed result without panicking or mutating unrelated state.
    Performance: Runs entirely in memory in time proportional to the size of its input with no external network or disk waits.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Business Impact: Returns the default initial leadership state (`lead` mode, epoch 0, no active lead). Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Parameters: None
    Returns: `LeadState` owned by the caller, constructed deterministically by `initial`.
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
    pub fn initial() -> LeadState {
        LeadState {
            mode: CoordinationMode::Lead,
            lead_agent: None,
            lead_epoch: 0,
            acquired_ms: 0,
            expires_ms: 0,
        }
    }

    /*
    Purpose: Returns the active lead agent only if its leadership lease has not expired at `now_ms`. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Algorithm: Returns the active lead agent only if its leadership lease has not expired at `now_ms`. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Business Rules Applied: - Returns the active lead agent only if its leadership lease has not expired at `now_ms`. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Validation Steps: - `active_lead` is infallible and relies on Rust's static parameter types; it has no failure path that returns an error.
    Side Effects: - `active_lead` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state.
    Domain Errors: None: infallible operation with no error path.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns the deterministic computed result without panicking or mutating unrelated state.
    Performance: Runs entirely in memory in time proportional to the size of its input with no external network or disk waits.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Business Impact: Returns the active lead agent only if its leadership lease has not expired at `now_ms`. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Parameters: - `now_ms`: Input argument `now_ms` of type `u64` passed to `active_lead`. Taken by value by the callee.
    Returns: `Option<&AgentId>` returning `Some` with the resolved value when present, or `None` when no matching entry exists.
    Generics: No generic type parameters: every concrete type in the signature or definition is fixed.
    Lifetimes: The returned `Option<&AgentId>` borrows from the receiver or input reference for the elided lifetime.
    Created_on: 19th-Dec-2026
    Created_by: Rusty
    Updated_on: N/A
    Updated_by: N/A
    Reviewed_by: Tyler (Senior Domain Architect)
    Review_date: N/A
    Domain_expert: Sonny (Domain Expert)
    Related_tickets: N/A
    */
    pub fn active_lead(&self, now_ms: u64) -> Option<&AgentId> {
        if self.expires_ms > now_ms {
            self.lead_agent.as_ref()
        } else {
            None
        }
    }

    /*
    Purpose: Remaining leadership TTL in seconds at `now_ms`. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Algorithm: Remaining leadership TTL in seconds at `now_ms`. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Business Rules Applied: - Remaining leadership TTL in seconds at `now_ms`. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Validation Steps: - `remaining_secs` is infallible and relies on Rust's static parameter types; it has no failure path that returns an error.
    Side Effects: - `remaining_secs` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state.
    Domain Errors: None: infallible operation with no error path.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns the deterministic computed result without panicking or mutating unrelated state.
    Performance: Runs entirely in memory in time proportional to the size of its input with no external network or disk waits.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Business Impact: Remaining leadership TTL in seconds at `now_ms`. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Parameters: - `now_ms`: Input argument `now_ms` of type `u64` passed to `remaining_secs`. Taken by value by the callee.
    Returns: `u64` owned by the caller, constructed deterministically by `remaining_secs`.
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
    pub fn remaining_secs(&self, now_ms: u64) -> u64 {
        if self.lead_agent.is_some() {
            self.expires_ms.saturating_sub(now_ms) / 1000
        } else {
            0
        }
    }

    /*
    Purpose: Serializes this leadership state into a `Json` object. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing). Part of the leases domain crate implementing heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing for parallel coding agents.
    Algorithm: Serializes this leadership state into a `Json` object. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Business Rules Applied: - Serializes this leadership state into a `Json` object. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Validation Steps: - `to_json` is infallible and relies on Rust's static parameter types; it has no failure path that returns an error.
    Side Effects: - `to_json` performs no I/O or external mutation; it computes its result strictly from its arguments and in-memory state.
    Domain Errors: None: infallible operation with no error path.
    Pre/Post Conditions: Pre: caller supplies values satisfying Rust parameter types. Post: returns the deterministic computed result without panicking or mutating unrelated state.
    Performance: Runs entirely in memory in time proportional to the size of its input with no external network or disk waits.
    Thread Safety: Holds no unsynchronized shared mutable state and uses only `Send + Sync` ports or immutable values, so concurrent calls are safe.
    Business Impact: Serializes this leadership state into a `Json` object. Belongs to the leases domain module (heartbeat TTL path/glob leases and monotonic lead_epoch leadership fencing).
    Parameters: - `now_ms`: Input argument `now_ms` of type `u64` passed to `to_json`. Taken by value by the callee.
    Returns: `Json` owned by the caller, constructed deterministically by `to_json`.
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
    pub fn to_json(&self, now_ms: u64) -> Json {
        let active = match self.active_lead(now_ms) {
            Some(agent) => Json::from(agent.as_str()),
            None => Json::Null,
        };
        Json::obj([
            ("mode", Json::from(self.mode.as_str())),
            ("lead_agent", active),
            ("lead_epoch", Json::from(self.lead_epoch)),
            ("acquired_ms", Json::from(self.acquired_ms)),
            ("expires_ms", Json::from(self.expires_ms)),
            ("remaining_secs", Json::from(self.remaining_secs(now_ms))),
        ])
    }
}
