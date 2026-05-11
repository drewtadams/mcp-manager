import { useEffect, useState } from "react";
import { AddClientDialog } from "./components/AddClientDialog";
import { AllServersView } from "./components/AllServersView";
import { ClientTabs } from "./components/ClientTabs";
import { LogsView } from "./components/LogsView";
import { ProcessList } from "./components/ProcessList";
import { ServerList } from "./components/ServerList";
import { Sidebar, type Tab } from "./components/Sidebar";
import { StatusBar } from "./components/StatusBar";
import { useAppStore } from "./store";

export default function App() {
  const [tab, setTab] = useState<Tab>("servers");
  const [addClientOpen, setAddClientOpen] = useState(false);
  const {
    refreshProcesses,
    refreshConfigs,
    configs,
    activeClient,
    setActiveClient,
  } = useAppStore();

  useEffect(() => {
    refreshProcesses();
    refreshConfigs();
    const interval = setInterval(() => {
      refreshProcesses();
      refreshConfigs();
    }, 30_000);
    return () => clearInterval(interval);
  }, [refreshProcesses, refreshConfigs]);

  return (
    <div className="flex flex-col h-screen bg-zinc-950 text-zinc-100">
      <div className="flex flex-1 overflow-hidden">
        <Sidebar activeTab={tab} onTabChange={setTab} />
        <main className="flex-1 overflow-auto p-4">
          {tab === "processes" ? (
            <ProcessList />
          ) : tab === "logs" ? (
            <LogsView />
          ) : (
            <>
              <h1 className="text-lg font-semibold mb-4">
                MCP Server Configs
              </h1>
              <ClientTabs
                configs={configs}
                activeClient={activeClient}
                onSelect={setActiveClient}
                onAddClient={() => setAddClientOpen(true)}
              />
              {activeClient === "all" ? <AllServersView /> : <ServerList />}
            </>
          )}
        </main>
      </div>
      <StatusBar />
      {addClientOpen && <AddClientDialog onClose={() => setAddClientOpen(false)} />}
    </div>
  );
}
