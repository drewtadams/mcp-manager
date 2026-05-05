use crate::config::{self, Client, ClientConfig, SchemaKind};
use crate::error::AppError;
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
pub fn restart_process(
    pid: u32,
    command: String,
    args: Vec<String>,
    env: std::collections::HashMap<String, String>,
) -> Result<(), AppError> {
    process::kill_by_pid(pid);
    std::thread::sleep(std::time::Duration::from_millis(200));
    std::process::Command::new(&command)
        .args(&args)
        .envs(&env)
        .spawn()
        .map_err(|e| AppError::Process(format!("Failed to restart {}: {}", command, e)))?;
    Ok(())
}
