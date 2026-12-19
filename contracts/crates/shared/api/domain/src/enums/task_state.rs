//! Task lifecycle states in the dependency-aware DAG.

/*
Purpose: Closed set of task lifecycle states tracked in the coordinator DAG.
*/
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TaskState {
    Open,
    Claimed,
    Handoff,
    ReadyToLand,
    Landed,
    Cancelled,
}

impl TaskState {
    /*
    Purpose: Returns the stable wire spelling for this task state.
    Returns: `&'static str`.
    */
    pub fn as_str(self) -> &'static str {
        match self {
            TaskState::Open => "open",
            TaskState::Claimed => "claimed",
            TaskState::Handoff => "handoff",
            TaskState::ReadyToLand => "ready_to_land",
            TaskState::Landed => "landed",
            TaskState::Cancelled => "cancelled",
        }
    }

    /*
    Purpose: Parses a wire state name into a `TaskState`.
    Parameters:
    - `value` - input of type `&str`
    Returns: `Option<TaskState>`.
    */
    pub fn parse(value: &str) -> Option<TaskState> {
        match value.trim().to_ascii_lowercase().as_str() {
            "open" => Some(TaskState::Open),
            "claimed" => Some(TaskState::Claimed),
            "handoff" => Some(TaskState::Handoff),
            "ready_to_land" => Some(TaskState::ReadyToLand),
            "landed" => Some(TaskState::Landed),
            "cancelled" => Some(TaskState::Cancelled),
            _ => None,
        }
    }

    /*
    Purpose: Reports whether a task in this state satisfies downstream `depends_on` edges.
    Returns: `bool`.
    */
    pub fn unblocks_dependents(self) -> bool {
        matches!(self, TaskState::Landed)
    }

    /*
    Purpose: Reports whether a task in this state may be claimed by an agent.
    Returns: `bool`.
    */
    pub fn is_claimable(self) -> bool {
        matches!(self, TaskState::Open | TaskState::Handoff)
    }
}
