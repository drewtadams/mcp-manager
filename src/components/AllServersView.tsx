import { useState } from "react";
import { Commands } from "../lib/commands";
import { findMatchingProcess } from "../lib/match";
import { useAppStore } from "../store";
import { ServerRow } from "./ServerRow";

export function AllServersView() {
  const { configs, processes, copyServer, refreshConfigs } = useAppStore();
  const [syncingId, setSyncingId] = useState<string | null>(null);

  async function handleSync(sourceClientId: string, targetClientId: string) {
    setSyncingId(sourceClientId);
    try {
      await Commands.syncClientToClient(sourceClientId, targetClientId);
      await refreshConfigs();
    } finally {
      setSyncingId(null);
    }
  }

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

  function getSyncTargets(sourceClientId: string) {
    return configs
      .filter((c) => c.client.id !== sourceClientId && c.client.schema !== "contextServers")
      .map((c) => ({ clientId: c.client.id, label: c.client.label }));
  }

  return (
    <div className="space-y-4">
      {configs.map((config) => (
        <div key={config.client.id} className="border border-zinc-800 rounded overflow-hidden">
          <div className="px-4 py-2.5 bg-zinc-900 border-b border-zinc-800 flex items-center justify-between">
            <span className="text-sm font-medium">{config.client.label}</span>
            <div className="flex items-center gap-3 min-w-0">
              <span className="text-xs text-zinc-500 font-mono truncate max-w-xs" title={config.path}>
                {config.path}
              </span>
              {config.exists && config.servers.length > 0 && (() => {
                const targets = getSyncTargets(config.client.id);
                const isSyncing = syncingId === config.client.id;
                if (targets.length === 0) return null;
                return (
                  <select
                    value=""
                    disabled={isSyncing}
                    onChange={(e) => { if (e.target.value) handleSync(config.client.id, e.target.value); }}
                    className="shrink-0 px-2 py-1 text-xs bg-zinc-800 hover:bg-zinc-700 text-zinc-400 rounded cursor-pointer border border-zinc-700 transition-colors disabled:opacity-50"
                  >
                    <option value="" disabled>{isSyncing ? "Syncing…" : "Sync to…"}</option>
                    {targets.map((t) => (
                      <option key={t.clientId} value={t.clientId}>{t.label}</option>
                    ))}
                  </select>
                );
              })()}
            </div>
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
