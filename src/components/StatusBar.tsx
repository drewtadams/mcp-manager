import { useAppStore } from "../store";

function formatTime(ts: number | null): string {
  if (ts === null) return "Never";
  return new Date(ts).toLocaleTimeString();
}

export function StatusBar() {
  const { processError, configError, lastProcessRefresh, lastConfigRefresh } =
    useAppStore();

  const error = processError ?? configError;

  return (
    <div className="h-6 bg-zinc-900 border-t border-zinc-800 flex items-center px-3 text-xs text-zinc-500 gap-4 shrink-0">
      {error ? (
        <span className="text-red-400 truncate">{error}</span>
      ) : (
        <>
          <span>Processes: {formatTime(lastProcessRefresh)}</span>
          <span>Configs: {formatTime(lastConfigRefresh)}</span>
        </>
      )}
    </div>
  );
}
