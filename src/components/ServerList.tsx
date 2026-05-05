import { findMatchingProcess } from "../lib/match";
import { useAppStore } from "../store";
import { ServerRow } from "./ServerRow";

export function ServerList() {
  const {
    configs,
    configLoadState,
    configError,
    activeClient,
    refreshConfigs,
    processes,
  } = useAppStore();

  const config = configs.find((c) => c.client.id === activeClient);

  return (
    <div>
      <div className="flex items-center justify-between mb-3">
        <div
          className="text-xs text-zinc-500 truncate max-w-md font-mono"
          title={config?.path}
        >
          {config?.path ?? "—"}
        </div>
        <button
          onClick={refreshConfigs}
          disabled={configLoadState === "loading"}
          className="px-3 py-1 text-sm bg-zinc-700 hover:bg-zinc-600 rounded disabled:opacity-50 shrink-0 ml-2 transition-colors"
        >
          {configLoadState === "loading" ? "Refreshing…" : "Refresh"}
        </button>
      </div>

      {config?.client.schema === "contextServers" && (
        <div className="mb-3 px-3 py-2 rounded bg-zinc-800 border border-zinc-700 text-zinc-400 text-xs">
          This client uses a read-only schema. Servers are displayed but cannot be toggled here.
        </div>
      )}

      {config?.error && (
        <div className="mb-4 px-3 py-2 rounded bg-red-900/30 border border-red-800/50 text-red-400 text-sm font-mono">
          Parse error: {config.error}
        </div>
      )}

      {configError && (
        <div className="mb-4 p-3 bg-red-900/30 border border-red-800 rounded text-red-400 text-sm">
          {configError}
        </div>
      )}

      {!config?.exists ? (
        <p className="text-zinc-500 text-sm">Config file not found.</p>
      ) : config.servers.length === 0 ? (
        <p className="text-zinc-500 text-sm">No MCP servers configured.</p>
      ) : (
        <div className="border border-zinc-800 rounded overflow-hidden">
          {config.servers.map((server) => (
            <ServerRow
              key={server.name}
              server={server}
              client={config.client}
              runningProcess={findMatchingProcess(server, processes)}
            />
          ))}
        </div>
      )}
    </div>
  );
}
