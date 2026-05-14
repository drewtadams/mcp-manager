import { invoke } from "@tauri-apps/api/core";
import type { Client, ClientConfig, McpProcess, ProbeResult, SchemaKind } from "../types";

export const Commands = {
  listProcesses(): Promise<McpProcess[]> {
    return invoke<McpProcess[]>("list_processes");
  },
  killProcess(pid: number): Promise<void> {
    return invoke<void>("kill_process", { pid });
  },
  restartProcess(pid: number, command: string, args: string[], env: Record<string, string>): Promise<void> {
    return invoke<void>("restart_process", { pid, command, args, env });
  },
  readAllConfigs(): Promise<ClientConfig[]> {
    return invoke<ClientConfig[]>("read_all_configs");
  },
  readConfig(clientId: string): Promise<ClientConfig> {
    return invoke<ClientConfig>("read_config", { clientId });
  },
  setServerEnabled(clientId: string, serverName: string, enabled: boolean): Promise<void> {
    return invoke<void>("set_server_enabled", { clientId, serverName, enabled });
  },
  getConfigPath(clientId: string): Promise<string | null> {
    return invoke<string | null>("get_config_path", { clientId });
  },
  listClients(): Promise<Client[]> {
    return invoke<Client[]>("list_clients");
  },
  addClient(label: string, configPath: string, schema: SchemaKind): Promise<Client> {
    return invoke<Client>("add_client", { label, configPath, schema });
  },
  removeClient(clientId: string): Promise<void> {
    return invoke<void>("remove_client", { clientId });
  },
  probeServerTools(clientId: string, serverName: string): Promise<ProbeResult> {
    return invoke<ProbeResult>("probe_server_tools", { clientId, serverName });
  },
  copyServer(sourceClientId: string, serverName: string, targetClientId: string): Promise<void> {
    return invoke<void>("copy_server", { sourceClientId, serverName, targetClientId });
  },
  syncClientToClient(sourceClientId: string, targetClientId: string): Promise<void> {
    return invoke<void>("sync_client_to_client", { sourceClientId, targetClientId });
  },
};
