import { useState } from "react";
import { useAppStore } from "../store";
import type { McpProcess } from "../types";
import { ConfirmDialog } from "./ConfirmDialog";
import { formatUptime, formatMemory } from "../lib/format";
import { formatError } from "../lib/error";

interface Props {
  process: McpProcess;
}

export function ProcessRow({ process: proc }: Props) {
  const killProcess = useAppStore((s) => s.killProcess);
  const [confirming, setConfirming] = useState(false);
  const [killError, setKillError] = useState<string | null>(null);

  const displayName = proc.exe
    ? (proc.exe.split(/[/\\]/).pop() ?? proc.name)
    : proc.name;

  async function handleConfirmKill() {
    setConfirming(false);
    try {
      await killProcess(proc.pid);
    } catch (e) {
      setKillError(`Failed to kill process: ${formatError(e)}`);
    }
  }

  return (
    <>
      {confirming && (
        <ConfirmDialog
          title="Kill Process"
          message={`Kill ${proc.name} (PID ${proc.pid})?`}
          confirmLabel="Kill"
          onConfirm={handleConfirmKill}
          onCancel={() => setConfirming(false)}
        />
      )}
      <tr className="border-t border-zinc-800 hover:bg-zinc-900/50">
        <td className="px-3 py-2 text-zinc-400 font-mono text-xs">{proc.pid}</td>
        <td className="px-3 py-2">
          <div className="font-medium text-sm">{displayName}</div>
          <div
            className="text-xs text-zinc-500 truncate max-w-sm"
            title={proc.cmd.join(" ")}
          >
            {proc.cmd.join(" ")}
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
        </td>
        <td className="px-3 py-2 text-sm text-zinc-300">
          {formatMemory(proc.memoryKb)}
        </td>
        <td className="px-3 py-2 text-sm text-zinc-300">
          {formatUptime(proc.uptimeSecs)}
        </td>
        <td className="px-3 py-2">
          <button
            onClick={() => setConfirming(true)}
            className="px-2 py-1 text-xs bg-red-900/40 hover:bg-red-800/70 text-red-400 hover:text-red-200 rounded transition-colors"
          >
            Kill
          </button>
        </td>
      </tr>
    </>
  );
}
