import { findMatchingProcess } from "../lib/match";
import { useAppStore } from "../store";
import { ServerRow } from "./ServerRow";

export function AllServersView() {
  const { configs, processes, copyServer } = useAppStore();

  function getCopyTargets(serverName: string, sourceClientId: string) {
    return configs
      .filter(
        (c) =>
          c.client.id !== sourceClientId &&
          c.client.schema !== "contextServers" &&
          !c.servers.some((s) => s.name === serverName)
      )
      .map((c) => ({ clientId: c.client.id, label: c.client.label }));
  }

  return (
    <div className="space-y-4">
      {configs.map((config) => (
        <div key={config.client.id} className="border border-zinc-800 rounded overflow-hidden">
          <div className="px-4 py-2.5 bg-zinc-900 border-b border-zinc-800 flex items-center justify-between">
            <span className="text-sm font-medium">{config.client.label}</span>
            <span className="text-xs text-zinc-500 font-mono truncate max-w-xs" title={config.path}>
              {config.path}
            </span>
          </div>
          {!config.exists ? (
            <p className="px-4 py-3 text-zinc-500 text-sm">Config file not found.</p>
          ) : config.error ? (
            <p className="px-4 py-3 text-red-400 text-sm font-mono">Parse error: {config.error}</p>
          ) : config.servers.length === 0 ? (
            <p className="px-4 py-3 text-zinc-500 text-sm">No servers configured.</p>
          ) : (
            config.servers.map((server) => (
              <ServerRow
                key={server.name}
                server={server}
                client={config.client}
                runningProcess={findMatchingProcess(server, processes)}
                copyTargets={getCopyTargets(server.name, config.client.id)}
                onCopy={(targetClientId) => copyServer(config.client.id, server.name, targetClientId)}
              />
            ))
          )}
        </div>
      ))}
    </div>
  );
}
