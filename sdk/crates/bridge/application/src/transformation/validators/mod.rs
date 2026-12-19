//! Argument validator exports.

/*
Module Title: Bridge Application Args Validator
Module Description: Implements `args_validator` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Groups the `args_validator` declarations inside the bridge application crate (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Validators Provided:
- `req_str`: Reads a required non-empty string field from a JSON arguments object.
- `opt_str`: Reads an optional non-empty string field from a JSON arguments object.
- `opt_bool`: Reads an optional boolean field from a JSON arguments object.
- `opt_u64`: Reads an optional `u64` field from a JSON arguments object.
- `opt_string_list`: Reads an optional array of non-empty strings from a JSON arguments object.
- `req_agent`: Parses a required `AgentId` field.
- `opt_agent`: Parses an optional `AgentId` field.
- `req_task_id`: Parses a required `TaskId` field.
- `opt_task_id`: Parses an optional `TaskId` field.
- `parse_lead_action`: Parses a `LeadAction` field (defaults to `Status` if omitted).
- `parse_lease_action`: Parses a `LeaseAction` field (defaults to `Inspect` if omitted).
- `parse_lease_mode`: Parses a `LeaseMode` field (defaults to `Exclusive`).
Validation Contract:
- `req_str`: Reads a required non-empty string field from a JSON arguments object.
- `opt_str`: Reads an optional non-empty string field from a JSON arguments object.
- `opt_bool`: Reads an optional boolean field from a JSON arguments object.
- `opt_u64`: Reads an optional `u64` field from a JSON arguments object.
- `opt_string_list`: Reads an optional array of non-empty strings from a JSON arguments object.
- `req_agent`: Parses a required `AgentId` field.
- `opt_agent`: Parses an optional `AgentId` field.
- `req_task_id`: Parses a required `TaskId` field.
- `opt_task_id`: Parses an optional `TaskId` field.
- `parse_lead_action`: Parses a `LeadAction` field (defaults to `Status` if omitted).
- `parse_lease_action`: Parses a `LeaseAction` field (defaults to `Inspect` if omitted).
- `parse_lease_mode`: Parses a `LeaseMode` field (defaults to `Exclusive`).
Error Shape: Implements `args_validator` in the bridge module (unified coordinator orchestration, local host setup, CLI, and 9-tool stdio MCP server). Belongs to the bridge application module (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server).
Architecture Layer: Application layer
Bounded Context: Bridge context
Team: Coordinator maintainers
Related Modules:
- Organizes `args_validator` declarations inside the bridge application crate (unified coordinator orchestration, local host setup, CLI, and nine-tool stdio MCP server) under one clean module boundary.
- Keeps `args_validator` aligned with strict Hexagonal DDD dependency direction so domain, application, and presentation crates stay pure standard library.
Created_on: 19th-Dec-2026
Created_by: Rusty
Updated_on: N/A
Updated_by: N/A
Reviewed_by: Tyler (Senior Domain Architect)
Review_date: N/A
Domain_expert: Sonny (Domain Expert)
Related_tickets: N/A
*/
pub mod args_validator;
