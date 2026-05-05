import { create } from "zustand";
import type { ClientConfig, LoadState, McpProcess, ProbeResult, SchemaKind } from "../types";
import { Commands } from "../lib/commands";

interface AppState {
  processes: McpProcess[];
  processLoadState: LoadState;
  processError: string | null;
  lastProcessRefresh: number | null;

  configs: ClientConfig[];
  configLoadState: LoadState;
  configError: string | null;
  activeClient: string;
  lastConfigRefresh: number | null;

  refreshProcesses: () => Promise<void>;
  killProcess: (pid: number) => Promise<void>;
  restartProcess: (pid: number, command: string, args: string[], env: Record<string, string>) => Promise<void>;
  refreshConfigs: () => Promise<void>;
  setActiveClient: (clientId: string) => void;
  toggleServer: (clientId: string, serverName: string, enabled: boolean) => Promise<void>;
  addClient: (label: string, configPath: string, schema: SchemaKind) => Promise<void>;
  removeClient: (clientId: string) => Promise<void>;
  tokenCosts: Record<string, ProbeResult>;
  probingServers: Record<string, boolean>;
  probeServer: (clientId: string, serverName: string) => Promise<void>;
  copyServer: (sourceClientId: string, serverName: string, targetClientId: string) => Promise<void>;
}

export const useAppStore = create<AppState>((set, get) => ({
  processes: [],
  processLoadState: "idle",
  processError: null,
  lastProcessRefresh: null,

  configs: [],
  configLoadState: "idle",
  configError: null,
  activeClient: "",
  lastConfigRefresh: null,
  tokenCosts: {},
  probingServers: {},

  async refreshProcesses() {
    set({ processLoadState: "loading", processError: null });
    try {
      const processes = await Commands.listProcesses();
      set({ processes, processLoadState: "idle", lastProcessRefresh: Date.now() });
    } catch (e) {
      set({ processLoadState: "error", processError: String(e) });
    }
  },

  async killProcess(pid) {
    await Commands.killProcess(pid);
    await get().refreshProcesses();
  },

  async restartProcess(pid, command, args, env) {
    await Commands.restartProcess(pid, command, args, env);
    await get().refreshProcesses();
  },

  async refreshConfigs() {
    set({ configLoadState: "loading", configError: null });
    try {
      const [configs, processes] = await Promise.all([
        Commands.readAllConfigs(),
        Commands.listProcesses(),
      ]);
      set((state) => ({
        configs,
        processes,
        configLoadState: "idle",
        lastConfigRefresh: Date.now(),
        lastProcessRefresh: Date.now(),
        activeClient: state.activeClient || configs[0]?.client.id || "",
      }));
    } catch (e) {
      set({ configLoadState: "error", configError: String(e) });
    }
  },

  setActiveClient(clientId) {
    set({ activeClient: clientId });
  },

  async toggleServer(clientId, serverName, enabled) {
    await Commands.setServerEnabled(clientId, serverName, enabled);
    const updated = await Commands.readConfig(clientId);
    set((state) => ({
      configs: state.configs.map((c) => (c.client.id === clientId ? updated : c)),
    }));
  },

  async addClient(label, configPath, schema) {
    await Commands.addClient(label, configPath, schema);
    await get().refreshConfigs();
  },

  async probeServer(clientId, serverName) {
    const key = `${clientId}:${serverName}`;
    set((s) => ({ probingServers: { ...s.probingServers, [key]: true } }));
    try {
      const result = await Commands.probeServerTools(clientId, serverName);
      set((s) => ({ tokenCosts: { ...s.tokenCosts, [key]: result } }));
    } finally {
      set((s) => ({ probingServers: { ...s.probingServers, [key]: false } }));
    }
  },

  async copyServer(sourceClientId, serverName, targetClientId) {
    await Commands.copyServer(sourceClientId, serverName, targetClientId);
    await get().refreshConfigs();
  },

  async removeClient(clientId) {
    await Commands.removeClient(clientId);
    const { configs, activeClient } = get();
    await get().refreshConfigs();
    // If we removed the active client, switch to the first available
    if (activeClient === clientId) {
      const remaining = configs.filter((c) => c.client.id !== clientId);
      set({ activeClient: remaining[0]?.client.id || "" });
    }
  },
}));
