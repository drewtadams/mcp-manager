use crate::config::{self, Client, ClientConfig, SchemaKind};
use crate::error::AppError;
use crate::mcp_probe;
use crate::process::{self, McpProcess};

#[tauri::command]
pub fn list_processes() -> Result<Vec<McpProcess>, AppError> {
    Ok(process::list_mcp_processes())
}

#[tauri::command]
pub fn kill_process(pid: u32) -> Result<(), AppError> {
    if process::kill_by_pid(pid) { Ok(()) }
    else { Err(AppError::Process(format!("Process {} not found or could not be killed", pid))) }
}

#[tauri::command]
pub fn read_all_configs() -> Result<Vec<ClientConfig>, AppError> {
    Ok(config::all_clients().iter().map(|c| {
        config::read_client_config(c).unwrap_or_else(|e| ClientConfig {
            client: c.clone(),
            path: c.config_path.clone(),
            exists: true,
            servers: vec![],
            error: Some(e.to_string()),
        })
    }).collect())
}

#[tauri::command]
pub fn read_config(client_id: String) -> Result<ClientConfig, AppError> {
    let client = config::all_clients()
        .into_iter()
        .find(|c| c.id == client_id)
        .ok_or_else(|| AppError::ConfigNotFound(client_id.clone()))?;
    config::read_client_config(&client)
}

#[tauri::command]
pub fn set_server_enabled(client_id: String, server_name: String, enabled: bool) -> Result<(), AppError> {
    config::set_server_enabled(&client_id, &server_name, enabled)
}

#[tauri::command]
pub fn get_config_path(client_id: String) -> Option<String> {
    config::all_clients()
        .into_iter()
        .find(|c| c.id == client_id)
        .map(|c| c.config_path)
}

#[tauri::command]
pub fn list_clients() -> Vec<Client> {
    config::all_clients()
}

#[tauri::command]
pub fn add_client(label: String, config_path: String, schema: SchemaKind) -> Result<Client, AppError> {
    config::add_custom_client(label, config_path, schema)
}

#[tauri::command]
pub fn remove_client(client_id: String) -> Result<(), AppError> {
    config::remove_custom_client(&client_id)
}

#[tauri::command]
pub fn probe_server_tools(
    client_id: String,
    server_name: String,
) -> Result<mcp_probe::ProbeResult, AppError> {
    let client = config::all_clients()
        .into_iter()
        .find(|c| c.id == client_id)
        .ok_or_else(|| AppError::ConfigNotFound(client_id.clone()))?;
    let client_config = config::read_client_config(&client)?;
    let server = client_config
        .servers
        .into_iter()
        .find(|s| s.name == server_name)
        .ok_or_else(|| AppError::ConfigNotFound(format!("server: {}", server_name)))?;
    if server.command.is_empty() {
        return Err(AppError::Process(
            "Server uses URL-based transport; stdio probing is not supported".into(),
        ));
    }
    mcp_probe::probe_server(&server.command, &server.args, &server.env)
        .map_err(AppError::Process)
}

#[tauri::command]
pub fn sync_client_to_client(source_client_id: String, target_client_id: String) -> Result<(), AppError> {
    config::sync_client_to_client(&source_client_id, &target_client_id)
}

#[tauri::command]
pub fn copy_server(
    source_client_id: String,
    server_name: String,
    target_client_id: String,
) -> Result<(), AppError> {
    config::copy_server(&source_client_id, &server_name, &target_client_id)
}

#[tauri::command]
pub fn restart_process(
    pid: u32,
    command: String,
    args: Vec<String>,
    env: std::collections::HashMap<String, String>,
) -> Result<(), AppError> {
    process::kill_by_pid(pid);
    std::thread::sleep(std::time::Duration::from_millis(200));
    #[cfg(target_os = "windows")]
    let spawn_result = match std::process::Command::new(&command).args(&args).envs(&env).spawn() {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            std::process::Command::new("cmd").arg("/c").arg(&command).args(&args).envs(&env).spawn()
        }
        other => other,
    };
    #[cfg(not(target_os = "windows"))]
    let spawn_result = std::process::Command::new(&command).args(&args).envs(&env).spawn();
    spawn_result.map_err(|e| AppError::Process(format!("Failed to restart {}: {}", command, e)))?;
    Ok(())
}
