//! Hard bounds and defaults enforced across the coordinator.

/// Default TTL in seconds for path/glob leases (5 minutes).
pub const DEFAULT_LEASE_TTL_SECS: u64 = 300;

/// Minimum allowed lease TTL in seconds.
pub const MIN_LEASE_TTL_SECS: u64 = 5;

/// Maximum allowed lease TTL in seconds (24 hours).
pub const MAX_LEASE_TTL_SECS: u64 = 86_400;

/// Default TTL in seconds for the leadership lease (2 minutes).
pub const DEFAULT_LEAD_TTL_SECS: u64 = 120;

/// Maximum JSON nesting depth accepted by the RFC 8259 parser.
pub const JSON_MAX_DEPTH: usize = 64;

/// Maximum JSON-RPC stdio line length accepted by the MCP server (4 MiB).
pub const MAX_MCP_LINE_BYTES: usize = 4 * 1024 * 1024;

/// Maximum length of a task title in bytes.
pub const MAX_TITLE_BYTES: usize = 256;

/// Maximum length of an agent identifier in bytes.
pub const MAX_AGENT_ID_BYTES: usize = 64;

/// Maximum number of paths in a single lease or task request.
pub const MAX_PATHS_PER_REQUEST: usize = 128;

/// Maximum number of dependency edges on a single task.
pub const MAX_DEPS_PER_TASK: usize = 64;
