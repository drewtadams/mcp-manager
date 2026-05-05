use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};
use std::sync::mpsc;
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
    let mut child = Command::new(command)
        .args(args)
        .envs(env)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("Failed to spawn '{}': {}", command, e))?;

    let mut stdin = child.stdin.take().ok_or("Failed to get stdin")?;
    let stdout = child.stdout.take().ok_or("Failed to get stdout")?;

    let (tx, rx) = mpsc::channel::<Result<ProbeResult, String>>();

    std::thread::spawn(move || {
        let result = run_handshake(&mut stdin, stdout);
        let _ = tx.send(result);
    });

    let outcome = rx.recv_timeout(Duration::from_secs(30));

    // Always kill and reap the child process before returning.
    let _ = child.kill();
    let _ = child.wait();

    match outcome {
        Ok(result) => result,
        Err(mpsc::RecvTimeoutError::Timeout) => Err("Probe timed out after 30 seconds".into()),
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
