import { useState } from "react";
import { useAppStore } from "../store";
import type { Client, McpProcess, McpServerConfig } from "../types";
import { ConfirmDialog } from "./ConfirmDialog";
import { formatUptime, formatMemory, formatTokens } from "../lib/format";
import { formatError } from "../lib/error";

interface CopyTarget {
  clientId: string;
  label: string;
}

interface Props {
  server: McpServerConfig;
  client: Client;
  runningProcess?: McpProcess;
  copyTargets?: CopyTarget[];
  onCopy?: (targetClientId: string) => void;
}

export function ServerRow({ server, client, runningProcess, copyTargets, onCopy }: Props) {
  const { toggleServer, killProcess, restartProcess, tokenCosts, probingServers } = useAppStore();
  const probeKey = `${client.id}:${server.name}`;
  const tokenCost = tokenCosts[probeKey];
  const isProbing = probingServers[probeKey] ?? false;
  const probeError = useAppStore((s) => s.probeErrors[probeKey]);
  const [toggling, setToggling] = useState(false);
  const [confirming, setConfirming] = useState(false);
  const [restartConfirming, setRestartConfirming] = useState(false);
  const [killError, setKillError] = useState<string | null>(null);

  const isReadOnly = client.schema === "contextServers";
  const cmdStr = [server.command, ...server.args].join(" ");

  async function handleToggle() {
    setToggling(true);
    try {
      await toggleServer(client.id, server.name, !server.enabled);
    } catch (e) {
      setKillError(`Failed to update server: ${formatError(e)}`);
    } finally {
      setToggling(false);
    }
  }

  async function handleConfirmKill() {
    if (!runningProcess) return;
    setConfirming(false);
    try {
      await killProcess(runningProcess.pid);
    } catch (e) {
      setKillError(`Failed to kill process: ${formatError(e)}`);
    }
  }

  async function handleConfirmRestart() {
    if (!runningProcess) return;
    setRestartConfirming(false);
    try {
      await restartProcess(runningProcess.pid, server.command, server.args, server.env);
    } catch (e) {
      setKillError(`Failed to restart process: ${formatError(e)}`);
    }
  }

  return (
    <>
      {confirming && runningProcess && (
        <ConfirmDialog
          title="Kill Server"
          message={`Kill ${server.name} (PID ${runningProcess.pid})?`}
          confirmLabel="Kill"
          onConfirm={handleConfirmKill}
          onCancel={() => setConfirming(false)}
        />
      )}
      {restartConfirming && runningProcess && (
        <ConfirmDialog
          title="Restart Server"
          message={`Restart ${server.name} (PID ${runningProcess.pid})?`}
          confirmLabel="Restart"
          onConfirm={handleConfirmRestart}
          onCancel={() => setRestartConfirming(false)}
        />
      )}
      <div className="flex items-center px-4 py-3 border-b border-zinc-800 last:border-0 hover:bg-zinc-900/30">
        <div className="flex-1 min-w-0 mr-4">
          <div className="flex items-center gap-2 mb-0.5 flex-wrap">
            <span className="font-medium text-sm">{server.name}</span>
            {runningProcess ? (
              <span className="inline-flex items-center gap-1 px-1.5 py-0.5 rounded text-xs bg-emerald-900/50 text-emerald-400 border border-emerald-800/50">
                <span className="w-1.5 h-1.5 rounded-full bg-emerald-400 inline-block" />
                PID {runningProcess.pid} · {formatMemory(runningProcess.memoryKb)} · {formatUptime(runningProcess.uptimeSecs)}
              </span>
            ) : (
              <span className="inline-flex items-center gap-1 px-1.5 py-0.5 rounded text-xs bg-zinc-800 text-zinc-500 border border-zinc-700">
                <span className="w-1.5 h-1.5 rounded-full bg-zinc-600 inline-block" />
                stopped
              </span>
            )}
            {tokenCost && (
              <span className="inline-flex items-center gap-1 px-1.5 py-0.5 rounded text-xs bg-violet-900/40 text-violet-400 border border-violet-800/50" title={tokenCost.tools.map(t => t.name).join(", ")}>
                {tokenCost.tools.length} tools · ~{formatTokens(tokenCost.totalTokens)} tokens
              </span>
            )}
            {isProbing && (
              <span className="text-xs text-zinc-600">scanning…</span>
            )}
            {probeError && !tokenCost && !isProbing && (
              <span className="text-xs text-amber-600 cursor-help" title={`Probe failed: ${probeError}`}>⚠</span>
            )}
          </div>
          <div
            className="text-xs text-zinc-500 truncate font-mono"
            title={cmdStr}
          >
            {cmdStr}
          </div>
          {killError && (
            <div className="flex items-center gap-1 mt-1 text-xs text-red-400">
              <span>{killError}</span>
              <button
                onClick={() => setKillError(null)}
                className="ml-1 text-red-400 hover:text-red-200 leading-none"
                aria-label="Dismiss error"
              >
                ×
              </button>
            </div>
          )}
        </div>

        <div className="flex items-center gap-2 shrink-0">
          {copyTargets && copyTargets.length > 0 && onCopy && (
            <select
              value=""
              onChange={(e) => { if (e.target.value) onCopy(e.target.value); }}
              className="px-2 py-1 text-xs bg-zinc-800 hover:bg-zinc-700 text-zinc-400 rounded cursor-pointer border border-zinc-700 transition-colors"
            >
              <option value="" disabled>Copy to…</option>
              {copyTargets.map((t) => (
                <option key={t.clientId} value={t.clientId}>{t.label}</option>
              ))}
            </select>
          )}
          {runningProcess && (
            <button
              onClick={() => setRestartConfirming(true)}
              className="px-2 py-1 text-xs bg-zinc-700 hover:bg-zinc-600 text-zinc-300 hover:text-zinc-100 rounded transition-colors"
            >
              Restart
            </button>
          )}
          {runningProcess && (
            <button
              onClick={() => setConfirming(true)}
              className="px-2 py-1 text-xs bg-red-900/40 hover:bg-red-800/70 text-red-400 hover:text-red-200 rounded transition-colors"
            >
              Kill
            </button>
          )}
          <button
            onClick={handleToggle}
            disabled={toggling || isReadOnly}
            className={`relative inline-flex h-5 w-9 shrink-0 cursor-pointer rounded-full border-2 border-transparent transition-colors duration-200 focus:outline-none disabled:opacity-50 ${
              server.enabled ? "bg-blue-600" : "bg-zinc-600"
            }`}
            role="switch"
            aria-checked={server.enabled}
            title={isReadOnly ? "Read-only client" : server.enabled ? "Disable server" : "Enable server"}
          >
            <span
              className={`pointer-events-none inline-block h-4 w-4 transform rounded-full bg-white shadow transition duration-200 ${
                server.enabled ? "translate-x-4" : "translate-x-0"
              }`}
            />
          </button>
        </div>
      </div>
    </>
  );
}
