import { useAppStore } from "../store";
import type { ClientConfig } from "../types";

interface Props {
  configs: ClientConfig[];
  activeClient: string;
  onSelect: (clientId: string) => void;
  onAddClient: () => void;
}

export function ClientTabs({ configs, activeClient, onSelect, onAddClient }: Props) {
  const { removeClient } = useAppStore();

  async function handleRemove(e: React.MouseEvent, clientId: string) {
    e.stopPropagation();
    if (!window.confirm("Remove this custom client?")) return;
    await removeClient(clientId);
  }

  return (
    <div className="flex border-b border-zinc-800 mb-4 items-end flex-wrap">
      <button
        onClick={() => onSelect("all")}
        className={`px-4 py-2 text-sm border-b-2 transition-colors whitespace-nowrap ${
          activeClient === "all"
            ? "border-blue-500 text-blue-400"
            : "border-transparent text-zinc-400 hover:text-zinc-200"
        }`}
      >
        All
      </button>
      {configs.map(({ client, exists }) => {
        const active = activeClient === client.id;
        return (
          <div key={client.id} className="relative flex items-center">
            <button
              onClick={() => onSelect(client.id)}
              className={`px-4 py-2 text-sm border-b-2 transition-colors whitespace-nowrap ${
                active
                  ? "border-blue-500 text-blue-400"
                  : "border-transparent text-zinc-400 hover:text-zinc-200"
              } ${!exists ? "opacity-50" : ""} ${!client.isBuiltin ? "pr-6" : ""}`}
            >
              {client.label}
              {!exists && <span className="ml-1.5 text-xs text-zinc-600">✕</span>}
              {!client.isBuiltin && <span className="ml-1 text-xs text-zinc-600" title="Custom client">●</span>}
            </button>
            {!client.isBuiltin && (
              <button
                onClick={(e) => handleRemove(e, client.id)}
                className="absolute right-1 top-1/2 -translate-y-1/2 text-zinc-600 hover:text-red-400 text-xs leading-none transition-colors"
                title="Remove client"
              >
                ✕
              </button>
            )}
          </div>
        );
      })}
      <button
        onClick={onAddClient}
        className="px-3 py-2 text-sm text-zinc-500 hover:text-zinc-200 transition-colors border-b-2 border-transparent"
        title="Add custom client"
      >
        +
      </button>
    </div>
  );
}
