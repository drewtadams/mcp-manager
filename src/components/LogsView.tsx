import { useAppStore } from "../store";

function fmt(ts: number) {
  return new Date(ts).toLocaleTimeString();
}

export function LogsView() {
  const { probeLogs, probingServers } = useAppStore();
  const activeProbes = Object.entries(probingServers)
    .filter(([, v]) => v)
    .map(([k]) => k);

  return (
    <div className="flex flex-col h-full">
      <div className="flex items-center justify-between mb-3">
        <h1 className="text-lg font-semibold">Probe Logs</h1>
        {activeProbes.length > 0 && (
          <span className="text-xs text-zinc-500">
            scanning {activeProbes.length} server{activeProbes.length > 1 ? "s" : ""}…
          </span>
        )}
      </div>

      {probeLogs.length === 0 ? (
        <p className="text-sm text-zinc-500">No probe results yet. Logs appear here once servers are scanned.</p>
      ) : (
        <div className="flex flex-col gap-2 overflow-auto">
          {[...probeLogs].reverse().map((log) => (
            <div
              key={log.id}
              className={`rounded border p-3 text-xs font-mono ${
                log.ok
                  ? "border-emerald-800/50 bg-emerald-950/30"
                  : "border-amber-800/50 bg-amber-950/20"
              }`}
            >
              <div className="flex items-center gap-2 mb-1 font-sans">
                <span className={log.ok ? "text-emerald-400" : "text-amber-400"}>
                  {log.ok ? "✓" : "✗"}
                </span>
                <span className="font-medium text-zinc-200">{log.serverName}</span>
                <span className="text-zinc-500">{log.clientId}</span>
                <span className="ml-auto text-zinc-600">{fmt(log.timestamp)}</span>
              </div>
              <pre className="whitespace-pre-wrap break-all text-zinc-300 select-all cursor-text">
                {log.message}
              </pre>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
