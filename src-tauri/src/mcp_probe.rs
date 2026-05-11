use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Command, Stdio};
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolDef {
    pub name: String,
    pub description: Option<String>,
    pub token_estimate: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProbeResult {
    pub tools: Vec<ToolDef>,
    pub total_tokens: u32,
}

pub fn probe_server(
    command: &str,
    args: &[String],
    env: &HashMap<String, String>,
) -> Result<ProbeResult, String> {
    let resolved_path = augmented_path(env.get("PATH").map(String::as_str));
    let mut child = spawn_child(command, args, env)
        .map_err(|e| format!("Failed to spawn '{}': {}\nPATH used: {}", command, e, resolved_path))?;

    let mut stdin = child.stdin.take().ok_or("Failed to get stdin")?;
    let stdout = child.stdout.take().ok_or("Failed to get stdout")?;
    let stderr = child.stderr.take().ok_or("Failed to get stderr")?;

    // Drain stderr in a background thread so it doesn't block the server.
    let stderr_buf: Arc<Mutex<String>> = Arc::new(Mutex::new(String::new()));
    let stderr_buf_clone = Arc::clone(&stderr_buf);
    std::thread::spawn(move || {
        let mut s = String::new();
        let _ = BufReader::new(stderr).read_to_string(&mut s);
        if let Ok(mut buf) = stderr_buf_clone.lock() {
            *buf = s;
        }
    });

    let (tx, rx) = mpsc::channel::<Result<ProbeResult, String>>();

    std::thread::spawn(move || {
        let result = run_handshake(&mut stdin, stdout);
        let _ = tx.send(result);
    });

    let outcome = rx.recv_timeout(Duration::from_secs(30));

    let _ = child.kill();
    let _ = child.wait();

    // Give stderr thread a moment to flush after the process dies.
    std::thread::sleep(Duration::from_millis(100));
    let stderr_out = stderr_buf.lock().map(|b| b.trim().to_string()).unwrap_or_default();

    let annotate = |msg: String| -> String {
        if stderr_out.is_empty() { msg }
        else { format!("{}\nstderr: {}", msg, stderr_out) }
    };

    match outcome {
        Ok(Ok(result)) => Ok(result),
        Ok(Err(e)) => Err(annotate(e)),
        Err(mpsc::RecvTimeoutError::Timeout) => Err(annotate("Probe timed out after 30 seconds".into())),
        Err(mpsc::RecvTimeoutError::Disconnected) => Err("Probe thread disconnected unexpectedly".into()),
    }
}

fn run_handshake(
    stdin: &mut impl Write,
    stdout: impl std::io::Read,
) -> Result<ProbeResult, String> {
    let mut reader = BufReader::new(stdout);

    // Step 1: Send initialize request.
    let init_msg = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"mcp-manager","version":"0.1.0"}}}"#;
    writeln!(stdin, "{}", init_msg).map_err(|e| format!("Write error: {}", e))?;

    // Step 2: Read initialize response (look for a line that has "id":1).
    read_response_for_id(&mut reader, 1)?;

    // Step 3: Send initialized notification.
    let notif_msg = r#"{"jsonrpc":"2.0","method":"notifications/initialized","params":{}}"#;
    writeln!(stdin, "{}", notif_msg).map_err(|e| format!("Write error: {}", e))?;

    // Step 4: Send tools/list request.
    let tools_msg = r#"{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}"#;
    writeln!(stdin, "{}", tools_msg).map_err(|e| format!("Write error: {}", e))?;

    // Step 5: Read tools/list response.
    let tools_response = read_response_for_id(&mut reader, 2)?;

    // Step 6: Parse tools from result.tools array.
    parse_tools_response(&tools_response)
}

/// Read lines from the reader until we find a JSON object whose top-level "id"
/// matches the expected value. Non-JSON lines and lines with a different id are
/// skipped. Returns the parsed Value on success.
fn read_response_for_id(
    reader: &mut impl BufRead,
    expected_id: u64,
) -> Result<Value, String> {
    let mut line = String::new();
    loop {
        line.clear();
        let n = reader
            .read_line(&mut line)
            .map_err(|e| format!("Read error: {}", e))?;
        if n == 0 {
            return Err(format!("Stream ended before receiving response for id {}", expected_id));
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let val: Value = match serde_json::from_str(trimmed) {
            Ok(v) => v,
            Err(_) => continue, // skip non-JSON lines
        };
        // Check if "id" matches.
        match val.get("id") {
            Some(id_val) if id_val.as_u64() == Some(expected_id) => return Ok(val),
            _ => continue, // skip lines with no id or different id
        }
    }
}

fn parse_tools_response(response: &Value) -> Result<ProbeResult, String> {
    let tools_arr = response
        .get("result")
        .and_then(|r| r.get("tools"))
        .and_then(|t| t.as_array())
        .ok_or_else(|| "tools/list response missing result.tools array".to_string())?;

    let mut tools = Vec::with_capacity(tools_arr.len());
    let mut total_tokens: u32 = 0;

    for tool_json in tools_arr {
        let name = tool_json
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let description = tool_json
            .get("description")
            .and_then(|v| v.as_str())
            .map(String::from);

        // Token estimate: ceil(raw_json_bytes / 4)
        let raw = serde_json::to_string(tool_json)
            .map_err(|e| format!("Failed to serialise tool: {}", e))?;
        let token_estimate = ((raw.len() as f64) / 4.0).ceil() as u32;

        total_tokens = total_tokens.saturating_add(token_estimate);
        tools.push(ToolDef { name, description, token_estimate });
    }

    Ok(ProbeResult { tools, total_tokens })
}

/// On Windows, read the user + system PATH from the registry so we have the
/// same set of directories a freshly-opened terminal would see, regardless of
/// what the Tauri GUI process happened to inherit.
#[cfg(target_os = "windows")]
fn registry_path() -> String {
    use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
    use winreg::RegKey;

    // Expand the handful of env-var placeholders that commonly appear in PATH.
    let expand = |s: String| -> String {
        let home = dirs::home_dir()
            .map(|h| h.to_string_lossy().into_owned())
            .unwrap_or_default();
        let local_app = std::env::var("LOCALAPPDATA").unwrap_or_default();
        let app_data = std::env::var("APPDATA").unwrap_or_default();
        s.replace("%USERPROFILE%", &home)
            .replace("%userprofile%", &home)
            .replace("%LOCALAPPDATA%", &local_app)
            .replace("%localappdata%", &local_app)
            .replace("%APPDATA%", &app_data)
            .replace("%appdata%", &app_data)
    };

    let user = RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey("Environment")
        .and_then(|k| k.get_value::<String, _>("Path"))
        .map(expand)
        .unwrap_or_default();

    let system = RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey("SYSTEM\\CurrentControlSet\\Control\\Session Manager\\Environment")
        .and_then(|k| k.get_value::<String, _>("Path"))
        .map(expand)
        .unwrap_or_default();

    format!("{};{}", user, system)
}

/// Build a PATH string that includes every directory a login shell would see.
/// On Windows we read the authoritative user+system PATH from the registry.
/// On other platforms we append common tool-installation directories that a
/// GUI app launched outside a terminal may be missing.
fn augmented_path(server_path_override: Option<&str>) -> String {
    let sep = if cfg!(windows) { ";" } else { ":" };

    // On Windows, prefer the registry PATH as the base — it reflects what was
    // set via System Properties regardless of what this process inherited.
    #[cfg(target_os = "windows")]
    let base = {
        let reg = registry_path();
        let inherited = server_path_override
            .map(String::from)
            .or_else(|| std::env::var("PATH").ok())
            .unwrap_or_default();
        // Merge: registry entries first (they are the canonical source), then
        // any paths that were somehow in the inherited env but not the registry.
        format!("{};{}", reg, inherited)
    };

    #[cfg(not(target_os = "windows"))]
    let base = server_path_override
        .map(String::from)
        .or_else(|| std::env::var("PATH").ok())
        .unwrap_or_default();

    let mut extras: Vec<String> = Vec::new();
    if let Some(home) = dirs::home_dir() {
        extras.push(home.join(".local").join("bin").to_string_lossy().into_owned());
        extras.push(home.join(".cargo").join("bin").to_string_lossy().into_owned());
        #[cfg(not(target_os = "windows"))]
        {
            extras.push("/usr/local/bin".into());
            extras.push(home.join(".npm-global").join("bin").to_string_lossy().into_owned());
        }
    }

    let mut path = base;
    for extra in extras {
        if !path.split(sep).any(|p| p == extra) {
            path.push_str(sep);
            path.push_str(&extra);
        }
    }
    path
}

/// On Windows, .cmd scripts (npx, uvx, etc.) require a shell to resolve.
/// On Unix, spawn the command directly.
/// Try spawning the command directly first (.exe binaries like uvx work this way).
/// Fall back to `cmd /c` if the direct spawn fails with NotFound — that handles
/// .cmd scripts like npx which require a shell to resolve.
fn spawn_child(
    command: &str,
    args: &[String],
    env: &HashMap<String, String>,
) -> std::io::Result<std::process::Child> {
    let path = augmented_path(env.get("PATH").map(String::as_str));

    let make = |prog: &str, pre: &[&str]| {
        let mut c = Command::new(prog);
        c.args(pre).arg(command).args(args)
            .envs(env)
            .env("PATH", &path)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        c
    };

    #[cfg(target_os = "windows")]
    {
        match make(command, &[]).spawn() {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => make("cmd", &["/c"]).spawn(),
            other => other,
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        make(command, &[]).spawn()
    }
}
