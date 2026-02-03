import { useEffect } from "react";
import { Sidebar } from "./components/layout/Sidebar";
import { Header } from "./components/layout/Header";
import { SkillList } from "./components/skill/SkillList";
import { SkillEditor } from "./components/skill/SkillEditor";
import { DiscoveryPanel } from "./components/skill/DiscoveryPanel";
import { useAppStore } from "./stores/app";
import "./App.css";

function App() {
  const { loadRegistry, selectedSkillId, isLoading, showDiscoveryPanel } = useAppStore();

  useEffect(() => {
    loadRegistry();
  }, [loadRegistry]);

  if (isLoading) {
    return (
      <div className="flex h-screen bg-slate-950 text-slate-200 items-center justify-center">
        <div className="text-slate-500">Loading...</div>
      </div>
    );
  }

  return (
    <div className="flex h-screen bg-slate-950 text-slate-200 font-sans">
      <Sidebar />
      <div className="flex-1 flex min-w-0">
        <div className="flex-1 flex flex-col min-w-0">
          <Header />
          <main className="flex-1 overflow-auto">
            {showDiscoveryPanel ? <DiscoveryPanel /> : <SkillList />}
          </main>
        </div>
        {selectedSkillId && (
          <div className="w-125 shrink-0">
            <SkillEditor />
          </div>
        )}
      </div>
    </div>
  );
}

export default App;
