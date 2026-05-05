type Tab = "processes" | "servers";

interface Props {
  activeTab: Tab;
  onTabChange: (tab: Tab) => void;
}

export function Sidebar({ activeTab, onTabChange }: Props) {
  return (
    <nav className="w-48 bg-zinc-900 border-r border-zinc-800 flex flex-col p-2 gap-1 shrink-0">
      <div className="px-3 py-2 text-xs font-semibold text-zinc-500 uppercase tracking-wider mb-1">
        MCP Manager
      </div>
      {(["processes", "servers"] as Tab[]).map((tab) => (
        <button
          key={tab}
          onClick={() => onTabChange(tab)}
          className={`w-full text-left px-3 py-2 rounded text-sm transition-colors ${
            activeTab === tab
              ? "bg-zinc-700 text-zinc-100"
              : "text-zinc-400 hover:bg-zinc-800 hover:text-zinc-200"
          }`}
        >
          {tab === "processes" ? "Processes" : "Servers"}
        </button>
      ))}
    </nav>
  );
}
