//! Product identity and runtime defaults for collie.

/// Default directory name inside the shared git common-dir holding collie state.
pub const STATE_DIR_NAME: &str = "collie";

/// SQLite database filename inside `<common-git-dir>/collie/`.
pub const STATE_DB_FILE: &str = "state.db";

/// Subdirectory inside `<common-git-dir>/collie/` holding managed task worktrees.
pub const WORKTREES_DIR_NAME: &str = "worktrees";

/// Branch name prefix used for collie-managed task branches (`collie/<task-id>`).
pub const BRANCH_PREFIX: &str = "collie/";

/// Environment variable pointing to an optional local `echo` Unix domain socket.
pub const ECHO_SOCKET_ENV: &str = "ECHO_SOCKET";

/// Protocol version advertised by the stdio MCP server.
pub const MCP_PROTOCOL_VERSION: &str = "2024-11-05";

/// Server name advertised in MCP `initialize` responses.
pub const MCP_SERVER_NAME: &str = "collie";
