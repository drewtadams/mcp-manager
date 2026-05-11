export type Tab = "processes" | "servers" | "logs";

interface Props {
  activeTab: Tab;
  onTabChange: (tab: Tab) => void;
}

const TABS: { id: Tab; label: string }[] = [
  { id: "servers", label: "Servers" },
  { id: "processes", label: "Processes" },
  { id: "logs", label: "Logs" },
];

export function Sidebar({ activeTab, onTabChange }: Props) {
  return (
    <nav className="w-48 bg-zinc-900 border-r border-zinc-800 flex flex-col p-2 gap-1 shrink-0">
      <div className="px-3 py-2 text-xs font-semibold text-zinc-500 uppercase tracking-wider mb-1">
        MCP Manager
      </div>
      {TABS.map(({ id, label }) => (
        <button
          key={id}
          onClick={() => onTabChange(id)}
          className={`w-full text-left px-3 py-2 rounded text-sm transition-colors ${
            activeTab === id
              ? "bg-zinc-700 text-zinc-100"
              : "text-zinc-400 hover:bg-zinc-800 hover:text-zinc-200"
          }`}
        >
          {label}
        </button>
      ))}
    </nav>
  );
}
