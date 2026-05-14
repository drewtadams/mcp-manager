mod commands;
mod config;
mod error;
mod mcp_probe;
mod process;
mod util;

pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            commands::list_processes,
            commands::kill_process,
            commands::restart_process,
            commands::read_all_configs,
            commands::read_config,
            commands::set_server_enabled,
            commands::get_config_path,
            commands::list_clients,
            commands::add_client,
            commands::remove_client,
            commands::probe_server_tools,
            commands::copy_server,
            commands::sync_client_to_client,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
