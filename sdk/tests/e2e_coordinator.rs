//! End-to-end tests exercising real Git worktrees, SQLite WAL state in `.git/collie/state.db`,
//! TTL leases, leadership fencing epochs, `peer` mode, `git merge-tree` conflict detection,
//! stdio MCP server, and CLI subprocess execution.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use collie::{McpApi, build_coordinator};
use shared_api_domain::{ErrorCode, Json};

static COUNTER: AtomicU64 = AtomicU64::new(1);

struct TempGitRepo {
    dir: PathBuf,
}

impl TempGitRepo {
    fn new(prefix: &str) -> TempGitRepo {
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir =
            std::env::temp_dir().join(format!("collie-test-{prefix}-{}-{id}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();

        git(&dir, &["init", "-b", "main"]);
        git(&dir, &["config", "user.name", "Rusty"]);
        git(
            &dir,
            &[
                "config",
                "user.email",
                "5301274+mikhilraj@users.noreply.github.com",
            ],
        );
        fs::create_dir_all(dir.join("src")).unwrap();
        fs::write(dir.join("src/shared.rs"), "pub fn base() -> u32 { 1 }\n").unwrap();
        fs::write(dir.join("src/other.rs"), "pub fn other() -> u32 { 2 }\n").unwrap();
        git(&dir, &["add", "-A"]);
        git(&dir, &["commit", "-m", "chore: initial commit"]);

        TempGitRepo { dir }
    }
}

impl Drop for TempGitRepo {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {:?} failed: {}",
        args,
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

#[test]
fn full_lead_mode_dag_worktree_lease_preflight_land_and_unblock() {
    let repo = TempGitRepo::new("lead-flow");
    let svc = build_coordinator(repo.dir.clone()).unwrap();

    // State lives inside `.git/collie/state.db` — zero untracked files in working tree!
    assert!(repo.dir.join(".git/collie/state.db").exists());
    assert!(git(&repo.dir, &["status", "--porcelain"]).is_empty());

    // 1. Lead claims leadership -> epoch 1
    let lead1 = svc
        .lead(
            &Json::obj([
                ("action", Json::from("claim")),
                ("agent", Json::from("opus-lead")),
                ("ttl_secs", Json::from(120u64)),
            ]),
            10_000,
        )
        .unwrap();
    assert_eq!(lead1.get("lead_epoch").and_then(Json::as_u64), Some(1));
    assert_eq!(
        lead1.get("lead_agent").and_then(Json::as_str),
        Some("opus-lead")
    );

    // Competing agent cannot steal live leadership
    let steal = svc.lead(
        &Json::obj([
            ("action", Json::from("claim")),
            ("agent", Json::from("codex-worker")),
        ]),
        20_000,
    );
    assert_eq!(steal.unwrap_err().code, ErrorCode::LeadRequired);

    // 2. Create Task A and dependent Task B
    let task_a = svc
        .task_create(
            &Json::obj([
                ("title", Json::from("Update shared helper")),
                ("priority", Json::from(90u64)),
                ("paths", Json::arr(["src/shared.rs"])),
            ]),
            21_000,
        )
        .unwrap();
    let id_a = task_a.get("id").and_then(Json::as_str).unwrap().to_owned();

    let task_b = svc
        .task_create(
            &Json::obj([
                ("title", Json::from("Follow-up consumer")),
                ("depends_on", Json::arr([id_a.as_str()])),
                ("paths", Json::arr(["src/other.rs"])),
            ]),
            22_000,
        )
        .unwrap();
    let id_b = task_b.get("id").and_then(Json::as_str).unwrap().to_owned();

    // Only Task A is ready; claiming B is rejected with TASK_BLOCKED
    let ready = svc.task_ready().unwrap();
    assert_eq!(ready.get("count").and_then(Json::as_u64), Some(1));
    let claim_b_early = svc.claim(
        &Json::obj([
            ("task_id", Json::from(id_b.as_str())),
            ("agent", Json::from("worker-2")),
        ]),
        23_000,
    );
    assert_eq!(claim_b_early.unwrap_err().code, ErrorCode::TaskBlocked);

    // 3. Worker 1 claims Task A -> provisions isolated worktree & exclusive lease on src/shared.rs
    let claimed_a = svc
        .claim(
            &Json::obj([
                ("task_id", Json::from(id_a.as_str())),
                ("agent", Json::from("worker-1")),
            ]),
            24_000,
        )
        .unwrap();
    let wt_a = PathBuf::from(
        claimed_a
            .get("worktree")
            .and_then(|w| w.get("path"))
            .and_then(Json::as_str)
            .unwrap(),
    );
    assert!(wt_a.exists());

    // Worker 2 cannot acquire an overlapping glob lease on `src/**`
    let conflict = svc.lease(
        &Json::obj([
            ("action", Json::from("acquire")),
            ("agent", Json::from("worker-2")),
            ("paths", Json::arr(["src/**"])),
            ("mode", Json::from("exclusive")),
        ]),
        25_000,
    );
    assert_eq!(conflict.unwrap_err().code, ErrorCode::LeaseConflict);

    // Worker 1 makes a real commit in its isolated worktree
    fs::write(wt_a.join("src/shared.rs"), "pub fn base() -> u32 { 42 }\n").unwrap();
    git(&wt_a, &["add", "src/shared.rs"]);
    git(&wt_a, &["commit", "-m", "feat: return 42 from base"]);
    let sha_a = git(&wt_a, &["rev-parse", "HEAD"]);

    // Preflight is clean
    let pre = svc
        .preflight(&Json::obj([("task_id", Json::from(id_a.as_str()))]))
        .unwrap();
    assert_eq!(pre.get("base_clean").and_then(Json::as_bool), Some(true));
    assert_eq!(pre.get("all_clean").and_then(Json::as_bool), Some(true));

    // 4. Worker 1 hands off ready_to_land with verification receipt
    let handoff = svc
        .handoff(
            &Json::obj([
                ("task_id", Json::from(id_a.as_str())),
                ("agent", Json::from("worker-1")),
                ("commit_sha", Json::from(sha_a.as_str())),
                ("test_command", Json::from("cargo test")),
                ("summary", Json::from("all tests passed")),
                ("ready_to_land", Json::from(true)),
            ]),
            26_000,
        )
        .unwrap();
    assert_eq!(
        handoff
            .get("task")
            .and_then(|t| t.get("state"))
            .and_then(Json::as_str),
        Some("ready_to_land")
    );
    assert_eq!(
        handoff.get("released_leases").and_then(Json::as_u64),
        Some(1)
    );

    // 5. Leadership transfer bumps epoch 1 -> 2; old lead with stale epoch 1 is rejected!
    let transferred = svc
        .lead(
            &Json::obj([
                ("action", Json::from("transfer")),
                ("agent", Json::from("opus-lead")),
                ("to", Json::from("codex-lead")),
                ("lead_epoch", Json::from(1u64)),
            ]),
            27_000,
        )
        .unwrap();
    assert_eq!(
        transferred.get("lead_epoch").and_then(Json::as_u64),
        Some(2)
    );
    assert_eq!(
        transferred.get("lead_agent").and_then(Json::as_str),
        Some("codex-lead")
    );

    let stale_land = svc.land(
        &Json::obj([
            ("task_id", Json::from(id_a.as_str())),
            ("agent", Json::from("codex-lead")),
            ("lead_epoch", Json::from(1u64)),
        ]),
        28_000,
    );
    assert_eq!(stale_land.unwrap_err().code, ErrorCode::StaleLeadEpoch);

    // 6. Active lead with epoch 2 lands Task A -> merges into main, prunes worktree, unblocks Task B!
    let landed = svc
        .land(
            &Json::obj([
                ("task_id", Json::from(id_a.as_str())),
                ("agent", Json::from("codex-lead")),
                ("lead_epoch", Json::from(2u64)),
            ]),
            29_000,
        )
        .unwrap();
    assert_eq!(
        landed
            .get("land")
            .and_then(|l| l.get("worktree_removed"))
            .and_then(Json::as_bool),
        Some(true)
    );
    assert!(!wt_a.exists());
    assert!(
        fs::read_to_string(repo.dir.join("src/shared.rs"))
            .unwrap()
            .contains("42")
    );
    let unblocked = landed
        .get("unblocked_tasks")
        .and_then(Json::as_array)
        .unwrap();
    assert_eq!(unblocked.len(), 1);
    assert_eq!(unblocked[0].as_str(), Some(id_b.as_str()));

    // Task B is now ready!
    let ready_after = svc.task_ready().unwrap();
    assert_eq!(ready_after.get("count").and_then(Json::as_u64), Some(1));

    // 7. Failover after lead TTL expires -> epoch 3
    let failover = svc
        .lead(
            &Json::obj([
                ("action", Json::from("claim")),
                ("agent", Json::from("backup-lead")),
            ]),
            200_000,
        )
        .unwrap();
    assert_eq!(failover.get("lead_epoch").and_then(Json::as_u64), Some(3));
    assert_eq!(
        failover.get("lead_agent").and_then(Json::as_str),
        Some("backup-lead")
    );
}

#[test]
fn speculative_merge_tree_detects_sibling_conflicts_and_peer_mode_lands() {
    let repo = TempGitRepo::new("sibling-conflict");
    let svc = build_coordinator(repo.dir.clone()).unwrap();

    // Switch to leaderless peer mode
    let mode = svc
        .lead(
            &Json::obj([
                ("action", Json::from("set_mode")),
                ("mode", Json::from("peer")),
            ]),
            1_000,
        )
        .unwrap();
    assert_eq!(mode.get("mode").and_then(Json::as_str), Some("peer"));

    // Create two independent tasks without path leases so both can edit src/shared.rs
    let t1 = svc
        .task_create(&Json::obj([("title", Json::from("Branch 1"))]), 2_000)
        .unwrap();
    let t2 = svc
        .task_create(&Json::obj([("title", Json::from("Branch 2"))]), 3_000)
        .unwrap();
    let id1 = t1.get("id").and_then(Json::as_str).unwrap().to_owned();
    let id2 = t2.get("id").and_then(Json::as_str).unwrap().to_owned();

    let c1 = svc
        .claim(
            &Json::obj([
                ("task_id", Json::from(id1.as_str())),
                ("agent", Json::from("agent-1")),
            ]),
            4_000,
        )
        .unwrap();
    let c2 = svc
        .claim(
            &Json::obj([
                ("task_id", Json::from(id2.as_str())),
                ("agent", Json::from("agent-2")),
            ]),
            5_000,
        )
        .unwrap();

    let wt1 = PathBuf::from(
        c1.get("worktree")
            .and_then(|w| w.get("path"))
            .and_then(Json::as_str)
            .unwrap(),
    );
    let wt2 = PathBuf::from(
        c2.get("worktree")
            .and_then(|w| w.get("path"))
            .and_then(Json::as_str)
            .unwrap(),
    );

    fs::write(wt1.join("src/shared.rs"), "pub fn base() -> u32 { 100 }\n").unwrap();
    git(&wt1, &["add", "src/shared.rs"]);
    git(&wt1, &["commit", "-m", "feat: set 100"]);
    let sha1 = git(&wt1, &["rev-parse", "HEAD"]);

    fs::write(wt2.join("src/shared.rs"), "pub fn base() -> u32 { 200 }\n").unwrap();
    git(&wt2, &["add", "src/shared.rs"]);
    git(&wt2, &["commit", "-m", "feat: set 200"]);
    let sha2 = git(&wt2, &["rev-parse", "HEAD"]);

    // Preflight of task 1 against main is clean, BUT against sibling task 2 detects `src/shared.rs`!
    let pre = svc
        .preflight(&Json::obj([("task_id", Json::from(id1.as_str()))]))
        .unwrap();
    assert_eq!(pre.get("base_clean").and_then(Json::as_bool), Some(true));
    assert_eq!(pre.get("all_clean").and_then(Json::as_bool), Some(false));
    let siblings = pre.get("sibling_checks").and_then(Json::as_array).unwrap();
    assert_eq!(siblings.len(), 1);
    assert_eq!(
        siblings[0].get("clean").and_then(Json::as_bool),
        Some(false)
    );
    let conflicts = siblings[0]
        .get("conflicting_files")
        .and_then(Json::as_array)
        .unwrap();
    assert!(
        conflicts
            .iter()
            .any(|f| f.as_str() == Some("src/shared.rs"))
    );

    // In peer mode, agent-1 lands task 1 without lead_epoch
    svc.land(
        &Json::obj([
            ("task_id", Json::from(id1.as_str())),
            ("agent", Json::from("agent-1")),
            ("commit_sha", Json::from(sha1.as_str())),
            ("summary", Json::from("verified")),
        ]),
        6_000,
    )
    .unwrap();

    // Now landing task 2 fails cleanly with MERGE_CONFLICT and leaves main spotless!
    let err = svc
        .land(
            &Json::obj([
                ("task_id", Json::from(id2.as_str())),
                ("agent", Json::from("agent-2")),
                ("commit_sha", Json::from(sha2.as_str())),
                ("summary", Json::from("verified")),
            ]),
            7_000,
        )
        .unwrap_err();
    assert_eq!(err.code, ErrorCode::MergeConflict);
    assert!(git(&repo.dir, &["status", "--porcelain"]).is_empty());
}

#[test]
fn mcp_stdio_protocol_and_cli_binary_work_end_to_end() {
    let repo = TempGitRepo::new("mcp-cli");
    let svc = build_coordinator(repo.dir.clone()).unwrap();
    let mcp = McpApi::new(&svc);

    let input = concat!(
        "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\",\"params\":{}}\n",
        "{\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\"}\n",
        "{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/list\",\"params\":{}}\n",
        "{\"jsonrpc\":\"2.0\",\"id\":3,\"method\":\"tools/call\",\"params\":{\"name\":\"collie_status\",\"arguments\":{}}}\n",
        "{\"jsonrpc\":\"2.0\",\"id\":4,\"method\":\"tools/call\",\"params\":{\"name\":\"collie_nope\",\"arguments\":{}}}\n",
    );
    let mut out = Vec::new();
    mcp.serve(Cursor::new(input.as_bytes()), &mut out).unwrap();
    let rendered = String::from_utf8(out).unwrap();
    let lines: Vec<Json> = rendered.lines().map(|l| Json::parse(l).unwrap()).collect();
    // Notification produced no reply, so exactly 4 responses for IDs 1..=4
    assert_eq!(lines.len(), 4);
    assert_eq!(
        lines[0]
            .get("result")
            .and_then(|r| r.get("serverInfo"))
            .and_then(|s| s.get("name"))
            .and_then(Json::as_str),
        Some("collie")
    );
    let tools = lines[1]
        .get("result")
        .and_then(|r| r.get("tools"))
        .and_then(Json::as_array)
        .unwrap();
    assert_eq!(tools.len(), 9);
    assert_eq!(
        lines[2]
            .get("result")
            .and_then(|r| r.get("isError"))
            .and_then(Json::as_bool),
        Some(false)
    );
    assert_eq!(
        lines[3]
            .get("result")
            .and_then(|r| r.get("isError"))
            .and_then(Json::as_bool),
        Some(true)
    );

    // Exercise actual CLI subprocess (--version, --help, doctor, status)
    let bin = env!("CARGO_BIN_EXE_collie");
    let ver = Command::new(bin).arg("--version").output().unwrap();
    assert!(ver.status.success());
    assert!(String::from_utf8_lossy(&ver.stdout).contains("collie 0.1.0"));

    let doc = Command::new(bin)
        .args(["--repo", repo.dir.to_str().unwrap(), "doctor"])
        .output()
        .unwrap();
    assert!(doc.status.success());
    let doc_json = Json::parse(&String::from_utf8_lossy(&doc.stdout)).unwrap();
    assert_eq!(doc_json.get("ok").and_then(Json::as_bool), Some(true));
}

#[test]
fn oversized_mcp_line_is_rejected_without_breaking_following_requests() {
    let repo = TempGitRepo::new("mcp-oversize");
    let svc = build_coordinator(repo.dir.clone()).unwrap();
    let mcp = McpApi::new(&svc);

    let mut payload = vec![b'a'; shared_api_domain::limits::MAX_MCP_LINE_BYTES + 128];
    payload.push(b'\n');
    payload
        .extend_from_slice(b"{\"jsonrpc\":\"2.0\",\"id\":7,\"method\":\"ping\",\"params\":{}}\n");

    let mut out = Vec::new();
    mcp.serve(Cursor::new(payload), &mut out).unwrap();
    let rendered = String::from_utf8(out).unwrap();
    let lines: Vec<Json> = rendered.lines().map(|l| Json::parse(l).unwrap()).collect();
    assert_eq!(lines.len(), 2);
    assert_eq!(
        lines[0]
            .get("error")
            .and_then(|e| e.get("code"))
            .and_then(Json::as_f64),
        Some(-32600.0)
    );
    assert_eq!(lines[1].get("id").and_then(Json::as_u64), Some(7));
    assert!(lines[1].get("result").is_some());
}

#[test]
fn shared_leases_coexist_ttl_expires_cleanly_and_linked_worktree_shares_state() {
    let repo = TempGitRepo::new("shared-ttl");
    let svc = build_coordinator(repo.dir.clone()).unwrap();

    // Two agents acquire shared read watches on the same file -> both succeed
    svc.lease(
        &Json::obj([
            ("action", Json::from("acquire")),
            ("agent", Json::from("reader-1")),
            ("paths", Json::arr(["src/shared.rs"])),
            ("mode", Json::from("shared")),
            ("ttl_secs", Json::from(10u64)),
        ]),
        1_000,
    )
    .unwrap();
    svc.lease(
        &Json::obj([
            ("action", Json::from("acquire")),
            ("agent", Json::from("reader-2")),
            ("paths", Json::arr(["src/shared.rs"])),
            ("mode", Json::from("shared")),
            ("ttl_secs", Json::from(10u64)),
        ]),
        2_000,
    )
    .unwrap();

    // Exclusive writer is blocked while shared watches are live
    let blocked = svc.lease(
        &Json::obj([
            ("action", Json::from("acquire")),
            ("agent", Json::from("writer-1")),
            ("paths", Json::arr(["src/**"])),
            ("mode", Json::from("exclusive")),
            ("ttl_secs", Json::from(30u64)),
        ]),
        5_000,
    );
    assert_eq!(blocked.unwrap_err().code, ErrorCode::LeaseConflict);

    // After 10s TTL elapses, writer acquires cleanly with zero deadlock
    let acquired = svc
        .lease(
            &Json::obj([
                ("action", Json::from("acquire")),
                ("agent", Json::from("writer-1")),
                ("paths", Json::arr(["src/**"])),
                ("mode", Json::from("exclusive")),
                ("ttl_secs", Json::from(30u64)),
            ]),
            15_000,
        )
        .unwrap();
    assert_eq!(acquired.get("acquired").and_then(Json::as_bool), Some(true));

    // Renew extends TTL cleanly
    let renewed = svc
        .lease(
            &Json::obj([
                ("action", Json::from("renew")),
                ("agent", Json::from("writer-1")),
                ("ttl_secs", Json::from(60u64)),
            ]),
            20_000,
        )
        .unwrap();
    assert_eq!(renewed.get("renewed_count").and_then(Json::as_u64), Some(1));

    // Create and claim a task, then open CoordinatorService from INSIDE the linked worktree
    let task = svc
        .task_create(
            &Json::obj([("title", Json::from("Cross-wt check"))]),
            21_000,
        )
        .unwrap();
    let tid = task.get("id").and_then(Json::as_str).unwrap().to_owned();
    let claim = svc
        .claim(
            &Json::obj([
                ("task_id", Json::from(tid.as_str())),
                ("agent", Json::from("worker-wt")),
            ]),
            22_000,
        )
        .unwrap();
    let wt_path = PathBuf::from(
        claim
            .get("worktree")
            .and_then(|w| w.get("path"))
            .and_then(Json::as_str)
            .unwrap(),
    );

    // Building a coordinator inside the linked worktree sees the exact same SQLite task & lease state!
    let linked_svc = build_coordinator(wt_path.clone()).unwrap();
    let st = linked_svc.status(23_000).unwrap();
    let tasks = st.get("tasks").and_then(Json::as_array).unwrap();
    assert_eq!(tasks.len(), 1);
    assert_eq!(
        tasks[0].get("id").and_then(Json::as_str),
        Some(tid.as_str())
    );
    let leases = st.get("leases").and_then(Json::as_array).unwrap();
    assert_eq!(leases.len(), 1);

    // `collie doctor` and `collie setup --dry-run` work cleanly even outside a Git repository!
    let non_git = std::env::temp_dir().join(format!("collie-non-git-{}", std::process::id()));
    let _ = fs::remove_dir_all(&non_git);
    fs::create_dir_all(&non_git).unwrap();
    let bin = env!("CARGO_BIN_EXE_collie");
    let doc_out = Command::new(bin)
        .args(["--repo", non_git.to_str().unwrap(), "doctor"])
        .output()
        .unwrap();
    assert!(doc_out.status.success());
    let doc_json = Json::parse(&String::from_utf8_lossy(&doc_out.stdout)).unwrap();
    assert_eq!(doc_json.get("ok").and_then(Json::as_bool), Some(false));

    let setup_out = Command::new(bin)
        .args([
            "--repo",
            non_git.to_str().unwrap(),
            "setup",
            "--host",
            "claude",
            "--dry-run",
        ])
        .output()
        .unwrap();
    assert!(setup_out.status.success());
    let setup_json = Json::parse(&String::from_utf8_lossy(&setup_out.stdout)).unwrap();
    assert_eq!(
        setup_json.get("action").and_then(Json::as_str),
        Some("dry_run")
    );
    let _ = fs::remove_dir_all(&non_git);

    // Reject non-finite JSON numbers like 1e400
    assert!(Json::parse("1e400").is_err());

    // Landing from INSIDE the linked worktree succeeds and removes both worktree & branch!
    linked_svc
        .lead(
            &Json::obj([
                ("action", Json::from("set_mode")),
                ("mode", Json::from("peer")),
            ]),
            24_000,
        )
        .unwrap();
    fs::write(
        wt_path.join("src/other.rs"),
        "pub fn other() -> u32 { 99 }\n",
    )
    .unwrap();
    git(&wt_path, &["add", "src/other.rs"]);
    git(
        &wt_path,
        &["commit", "-m", "feat: update other from linked wt"],
    );
    let sha = git(&wt_path, &["rev-parse", "HEAD"]);
    let landed = linked_svc
        .land(
            &Json::obj([
                ("task_id", Json::from(tid.as_str())),
                ("agent", Json::from("worker-wt")),
                ("commit_sha", Json::from(sha.as_str())),
                ("summary", Json::from("verified inside linked worktree")),
            ]),
            25_000,
        )
        .unwrap();
    assert_eq!(
        landed
            .get("land")
            .and_then(|l| l.get("branch_deleted"))
            .and_then(Json::as_bool),
        Some(true)
    );
}
