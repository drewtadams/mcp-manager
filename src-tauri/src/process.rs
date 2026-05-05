use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};
use sysinfo::{ProcessRefreshKind, System, UpdateKind};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpProcess {
    pub pid: u32,
    pub name: String,
    pub cmd: Vec<String>,
    pub exe: String,
    pub memory_kb: u64,
    pub start_time: u64,
    pub uptime_secs: u64,
}

pub fn list_mcp_processes() -> Vec<McpProcess> {
    let mut sys = System::new();
    sys.refresh_processes_specifics(
        ProcessRefreshKind::new()
            .with_memory()
            .with_exe(UpdateKind::Always)
            .with_cmd(UpdateKind::Always),
    );

    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    sys.processes()
        .values()
        .filter(|p| is_mcp_process(p))
        .map(|p| {
            let start = p.start_time();
            McpProcess {
                pid: p.pid().as_u32(),
                name: p.name().to_string(),
                cmd: p.cmd().to_vec(),
                exe: p
                    .exe()
                    .map(|path| path.to_string_lossy().to_string())
                    .unwrap_or_default(),
                memory_kb: p.memory() / 1024,
                start_time: start,
                uptime_secs: now.saturating_sub(start),
            }
        })
        .collect()
}

pub fn kill_by_pid(pid: u32) -> bool {
    let mut sys = System::new();
    let pid_obj = sysinfo::Pid::from(pid as usize);
    sys.refresh_process(pid_obj);
    if let Some(proc_) = sys.process(pid_obj) {
        proc_.kill()
    } else {
        false
    }
}

fn is_mcp_process(p: &sysinfo::Process) -> bool {
    let cmd = p
        .cmd()
        .iter()
        .map(|s| s.to_lowercase())
        .collect::<Vec<_>>()
        .join(" ");

    // Require specific MCP server patterns, not just the substring "mcp".
    // "mcp" alone matches too many unrelated processes (system services,
    // our own app, paths that happen to contain those letters).
    cmd.contains("mcp-server")         // npx/uvx mcp-server-*, node mcp-server/index.js
        || cmd.contains("mcp_server")  // python -m mcp_server_sqlite
        || cmd.contains("@modelcontextprotocol") // @modelcontextprotocol/server-*
        || p.name().to_lowercase().starts_with("mcp-") // binary named mcp-something
}
