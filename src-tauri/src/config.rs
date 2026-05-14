use crate::error::{AppError, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum SchemaKind {
    McpServers,
    ContextServers,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Client {
    pub id: String,
    pub label: String,
    pub config_path: String,
    pub schema: SchemaKind,
    pub is_builtin: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpServerConfig {
    pub name: String,
    pub command: String,
    pub args: Vec<String>,
    pub env: HashMap<String, String>,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClientConfig {
    pub client: Client,
    pub path: String,
    pub exists: bool,
    pub servers: Vec<McpServerConfig>,
    pub error: Option<String>,
}

pub fn builtin_clients() -> Vec<Client> {
    let home = dirs::home_dir();
    let mut clients = Vec::new();

    // Global ~/.mcp.json
    if let Some(h) = &home {
        clients.push(Client {
            id: "global-mcp".into(),
            label: "Global".into(),
            config_path: h.join(".mcp.json").to_string_lossy().into_owned(),
            schema: SchemaKind::McpServers,
            is_builtin: true,
        });
    }

    // Claude Desktop
    #[cfg(target_os = "windows")]
    let claude_desktop_path = std::env::var("APPDATA").ok()
        .map(|p| PathBuf::from(p).join("Claude").join("claude_desktop_config.json"));
    #[cfg(target_os = "macos")]
    let claude_desktop_path = home.as_ref()
        .map(|h| h.join("Library").join("Application Support").join("Claude").join("claude_desktop_config.json"));
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let claude_desktop_path: Option<PathBuf> = None;

    if let Some(p) = claude_desktop_path {
        clients.push(Client {
            id: "claude-desktop".into(),
            label: "Claude Desktop".into(),
            config_path: p.to_string_lossy().into_owned(),
            schema: SchemaKind::McpServers,
            is_builtin: true,
        });
    }

    // Claude Code
    if let Some(h) = &home {
        clients.push(Client {
            id: "claude-code".into(),
            label: "Claude Code".into(),
            config_path: h.join(".claude").join("settings.json").to_string_lossy().into_owned(),
            schema: SchemaKind::McpServers,
            is_builtin: true,
        });
    }

    // Cursor
    if let Some(h) = &home {
        clients.push(Client {
            id: "cursor".into(),
            label: "Cursor".into(),
            config_path: h.join(".cursor").join("mcp.json").to_string_lossy().into_owned(),
            schema: SchemaKind::McpServers,
            is_builtin: true,
        });
    }

    // Windsurf
    if let Some(h) = &home {
        clients.push(Client {
            id: "windsurf".into(),
            label: "Windsurf".into(),
            config_path: h.join(".codeium").join("windsurf").join("mcp_config.json").to_string_lossy().into_owned(),
            schema: SchemaKind::McpServers,
            is_builtin: true,
        });
    }

    // Zed
    #[cfg(target_os = "windows")]
    let zed_path = std::env::var("LOCALAPPDATA").ok()
        .map(|p| PathBuf::from(p).join("Zed").join("settings.json"));
    #[cfg(not(target_os = "windows"))]
    let zed_path = home.as_ref()
        .map(|h| h.join(".config").join("zed").join("settings.json"));

    if let Some(p) = zed_path {
        clients.push(Client {
            id: "zed".into(),
            label: "Zed".into(),
            config_path: p.to_string_lossy().into_owned(),
            schema: SchemaKind::ContextServers,
            is_builtin: true,
        });
    }

    // Continue.dev
    if let Some(h) = &home {
        clients.push(Client {
            id: "continue".into(),
            label: "Continue.dev".into(),
            config_path: h.join(".continue").join("config.json").to_string_lossy().into_owned(),
            schema: SchemaKind::McpServers,
            is_builtin: true,
        });
    }

    clients
}

fn custom_clients_path() -> Option<PathBuf> {
    dirs::home_dir().map(|h| h.join(".mcp-manager").join("clients.json"))
}

pub fn load_custom_clients() -> Vec<Client> {
    let path = match custom_clients_path() {
        Some(p) => p,
        None => return vec![],
    };
    if !path.exists() { return vec![]; }
    let content = std::fs::read_to_string(&path).unwrap_or_default();
    serde_json::from_str::<Vec<Client>>(&content).unwrap_or_default()
}

fn save_custom_clients(clients: &[Client]) -> Result<()> {
    let path = custom_clients_path()
        .ok_or_else(|| AppError::ConfigNotFound("home dir".into()))?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_string_pretty(clients)?;
    std::fs::write(&path, json)?;
    Ok(())
}

pub fn add_custom_client(label: String, config_path: String, schema: SchemaKind) -> Result<Client> {
    let mut existing = load_custom_clients();
    let base_id = slugify(&label);
    let id = unique_id(&base_id, &existing);
    let client = Client { id, label, config_path, schema, is_builtin: false };
    existing.push(client.clone());
    save_custom_clients(&existing)?;
    Ok(client)
}

pub fn remove_custom_client(id: &str) -> Result<()> {
    let mut clients = load_custom_clients();
    let before = clients.len();
    clients.retain(|c| c.id != id);
    if clients.len() == before {
        return Err(AppError::ConfigNotFound(format!("custom client: {}", id)));
    }
    save_custom_clients(&clients)
}

pub fn all_clients() -> Vec<Client> {
    let mut clients = builtin_clients();
    clients.extend(load_custom_clients());
    clients
}

fn slugify(label: &str) -> String {
    label.to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

fn unique_id(base: &str, existing: &[Client]) -> String {
    let ids: std::collections::HashSet<&str> = existing.iter().map(|c| c.id.as_str()).collect();
    if !ids.contains(base) { return base.to_string(); }
    (2..).map(|n| format!("{}-{}", base, n))
        .find(|id| !ids.contains(id.as_str()))
        .unwrap()
}

pub fn read_client_config(client: &Client) -> Result<ClientConfig> {
    let path = PathBuf::from(&client.config_path);

    if !path.exists() {
        return Ok(ClientConfig {
            client: client.clone(),
            path: client.config_path.clone(),
            exists: false,
            servers: vec![],
            error: None,
        });
    }

    let content = std::fs::read_to_string(&path)?;
    let json: Value = json5::from_str(&content)
        .map_err(|e| AppError::Json(format!("Parse error in {}: {}", client.config_path, e)))?;

    let servers = match client.schema {
        SchemaKind::McpServers => parse_servers_mcp(&json),
        SchemaKind::ContextServers => parse_servers_zed(&json),
    };

    Ok(ClientConfig {
        client: client.clone(),
        path: client.config_path.clone(),
        exists: true,
        servers,
        error: None,
    })
}

fn parse_servers_mcp(json: &Value) -> Vec<McpServerConfig> {
    let map = match json.get("mcpServers").and_then(|v| v.as_object()) {
        Some(m) => m,
        None => return vec![],
    };
    map.iter().map(|(name, val)| {
        let command = val.get("command").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let args = val.get("args").and_then(|v| v.as_array())
            .map(|arr| arr.iter().filter_map(|v| v.as_str()).map(String::from).collect())
            .unwrap_or_default();
        let env = val.get("env").and_then(|v| v.as_object())
            .map(|obj| obj.iter().filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string()))).collect())
            .unwrap_or_default();
        let disabled = val.get("disabled").and_then(|v| v.as_bool()).unwrap_or(false);
        McpServerConfig { name: name.clone(), command, args, env, enabled: !disabled }
    }).collect()
}

fn parse_servers_zed(json: &Value) -> Vec<McpServerConfig> {
    let map = match json.get("context_servers").and_then(|v| v.as_object()) {
        Some(m) => m,
        None => return vec![],
    };
    map.iter().map(|(name, _val)| {
        // Zed manages server startup itself; command/args are not exposed in its config.
        McpServerConfig {
            name: name.clone(),
            command: String::new(),
            args: vec![],
            env: HashMap::new(),
            enabled: true,
        }
    }).collect()
}

pub fn sync_client_to_client(source_client_id: &str, target_client_id: &str) -> Result<()> {
    let source_client = all_clients()
        .into_iter()
        .find(|c| c.id == source_client_id)
        .ok_or_else(|| AppError::ConfigNotFound(format!("client: {}", source_client_id)))?;
    let source_config = read_client_config(&source_client)?;

    let target_client = all_clients()
        .into_iter()
        .find(|c| c.id == target_client_id)
        .ok_or_else(|| AppError::ConfigNotFound(format!("client: {}", target_client_id)))?;
    if target_client.schema == SchemaKind::ContextServers {
        return Err(AppError::ReadOnly(target_client.label.clone()));
    }

    let target_path = PathBuf::from(&target_client.config_path);
    let mut json: Value = if target_path.exists() {
        let content = std::fs::read_to_string(&target_path)?;
        json5::from_str(&content)
            .map_err(|e| AppError::Json(format!("Parse error in {}: {}", target_client.config_path, e)))?
    } else {
        serde_json::json!({})
    };

    if json.get("mcpServers").is_none() {
        json["mcpServers"] = serde_json::json!({});
    }

    for server in &source_config.servers {
        let mut server_obj = serde_json::json!({
            "command": server.command,
            "args": server.args,
            "env": server.env,
        });
        if !server.enabled {
            server_obj["disabled"] = Value::Bool(true);
        }
        json["mcpServers"][&server.name] = server_obj;
    }

    if let Some(parent) = target_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&target_path, serde_json::to_string_pretty(&json)?)?;
    Ok(())
}

pub fn copy_server(
    source_client_id: &str,
    server_name: &str,
    target_client_id: &str,
) -> Result<()> {
    // 1. Load source server config.
    let source_client = all_clients()
        .into_iter()
        .find(|c| c.id == source_client_id)
        .ok_or_else(|| AppError::ConfigNotFound(format!("client: {}", source_client_id)))?;
    let source_config = read_client_config(&source_client)?;
    let server = source_config
        .servers
        .into_iter()
        .find(|s| s.name == server_name)
        .ok_or_else(|| AppError::ConfigNotFound(format!("server: {}", server_name)))?;

    // 2. Load target client; reject read-only schemas.
    let target_client = all_clients()
        .into_iter()
        .find(|c| c.id == target_client_id)
        .ok_or_else(|| AppError::ConfigNotFound(format!("client: {}", target_client_id)))?;
    if target_client.schema == SchemaKind::ContextServers {
        return Err(AppError::ReadOnly(target_client.label.clone()));
    }

    let target_path = PathBuf::from(&target_client.config_path);

    // 3. Read existing target config (or start fresh).
    let mut json: Value = if target_path.exists() {
        let content = std::fs::read_to_string(&target_path)?;
        json5::from_str(&content)
            .map_err(|e| AppError::Json(format!("Parse error in {}: {}", target_client.config_path, e)))?
    } else {
        serde_json::json!({})
    };

    // 4. Build the server JSON object.
    let mut server_obj = serde_json::json!({
        "command": server.command,
        "args": server.args,
        "env": server.env,
    });
    if !server.enabled {
        server_obj["disabled"] = Value::Bool(true);
    }

    // 5. Insert into json["mcpServers"][server_name], creating the key if absent.
    if json.get("mcpServers").is_none() {
        json["mcpServers"] = serde_json::json!({});
    }
    json["mcpServers"][server_name] = server_obj;

    // 6. Write back.
    if let Some(parent) = target_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&target_path, serde_json::to_string_pretty(&json)?)?;
    Ok(())
}

pub fn set_server_enabled(client_id: &str, server_name: &str, enabled: bool) -> Result<()> {
    let client = all_clients()
        .into_iter()
        .find(|c| c.id == client_id)
        .ok_or_else(|| AppError::ConfigNotFound(format!("client: {}", client_id)))?;

    if client.schema == SchemaKind::ContextServers {
        return Err(AppError::ReadOnly(client.label.clone()));
    }

    let path = PathBuf::from(&client.config_path);
    let content = std::fs::read_to_string(&path)?;
    let mut json: Value = json5::from_str(&content)
        .map_err(|e| AppError::Json(e.to_string()))?;

    if let Some(servers) = json.get_mut("mcpServers").and_then(|v| v.as_object_mut()) {
        if let Some(server) = servers.get_mut(server_name) {
            if let Some(obj) = server.as_object_mut() {
                if enabled { obj.remove("disabled"); }
                else { obj.insert("disabled".to_string(), Value::Bool(true)); }
            }
        }
    }

    std::fs::write(&path, serde_json::to_string_pretty(&json)?)?;
    Ok(())
}
