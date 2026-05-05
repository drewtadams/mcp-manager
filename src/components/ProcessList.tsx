import { useAppStore } from "../store";
import { ProcessRow } from "./ProcessRow";

export function ProcessList() {
  const { processes, processLoadState, processError, refreshProcesses } =
    useAppStore();

  return (
    <div>
      <div className="flex items-center justify-between mb-4">
        <h1 className="text-lg font-semibold">MCP Processes</h1>
        <button
          onClick={refreshProcesses}
          disabled={processLoadState === "loading"}
          className="px-3 py-1 text-sm bg-zinc-700 hover:bg-zinc-600 rounded disabled:opacity-50 transition-colors"
        >
          {processLoadState === "loading" ? "Refreshing…" : "Refresh"}
        </button>
      </div>

      {processError && (
        <div className="mb-4 p-3 bg-red-900/30 border border-red-800 rounded text-red-400 text-sm">
          {processError}
        </div>
      )}

      {processes.length === 0 && processLoadState !== "loading" ? (
        <p className="text-zinc-500 text-sm">No MCP processes found.</p>
      ) : (
        <div className="border border-zinc-800 rounded overflow-hidden">
          <table className="w-full text-sm">
            <thead className="bg-zinc-800">
              <tr>
                <th className="text-left px-3 py-2 text-zinc-400 font-medium w-20">
                  PID
                </th>
                <th className="text-left px-3 py-2 text-zinc-400 font-medium">
                  Name
                </th>
                <th className="text-left px-3 py-2 text-zinc-400 font-medium w-24">
                  Memory
                </th>
                <th className="text-left px-3 py-2 text-zinc-400 font-medium w-24">
                  Uptime
                </th>
                <th className="px-3 py-2 w-16"></th>
              </tr>
            </thead>
            <tbody>
              {processes.map((p) => (
                <ProcessRow key={p.pid} process={p} />
              ))}
            </tbody>
          </table>
        </div>
      )}
    </div>
  );
}
