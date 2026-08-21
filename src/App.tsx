import { useEffect, useState } from "react";
import { ChatPanel } from "./components/chat/ChatPanel";
import { SettingsDialog } from "./components/settings/SettingsDialog";
import { StepperPanel } from "./components/stepper/StepperPanel";
import { StackPanel } from "./components/stack/StackPanel";
import { MockupPreviewPanel } from "./components/mockup/MockupPreviewPanel";
import { ProjectSwitcher } from "./components/projects/ProjectSwitcher";
import { mockupList, projectGet, projectSetStage, stackList } from "./lib/tauri-commands";
import { onMockupCreated, onStackUpdated } from "./lib/events";
import type { Mockup, Project, StackEntry, StageId } from "./types";
import "./App.css";

function App() {
  const [settingsOpen, setSettingsOpen] = useState(false);
  const [project, setProject] = useState<Project | null>(null);
  const [stackEntries, setStackEntries] = useState<StackEntry[]>([]);
  const [mockups, setMockups] = useState<Mockup[]>([]);

  useEffect(() => {
    projectGet().then(setProject);
  }, []);

  useEffect(() => {
    if (!project) return;

    stackList().then(setStackEntries);
    mockupList().then(setMockups);

    const unlistenStack = onStackUpdated(() => {
      stackList().then(setStackEntries);
    });

    const unlistenMockup = onMockupCreated((mockup) => {
      setMockups((prev) => [...prev, mockup]);
    });

    return () => {
      unlistenStack.then((fn) => fn());
      unlistenMockup.then((fn) => fn());
    };
  }, [project?.id]);

  async function handleStageSelect(stage: StageId) {
    await projectSetStage(stage);
    setProject((prev) => (prev ? { ...prev, current_stage: stage } : prev));
  }

  return (
    <main className="app-shell">
      <header className="app-shell__header">
        <div className="app-shell__header-left">
          <h1>Anvilcrest</h1>
          <ProjectSwitcher activeProject={project} onProjectChange={setProject} />
        </div>
        <button className="app-shell__settings-btn" onClick={() => setSettingsOpen(true)}>
          Settings
        </button>
      </header>
      <div className="app-shell__body">
        <ChatPanel
          key={project?.id ?? "none"}
          onStageChange={(stage) => setProject((p) => (p ? { ...p, current_stage: stage } : p))}
        />
        <MockupPreviewPanel mockups={mockups} />
        <aside className="app-shell__side">
          <StepperPanel currentStage={project?.current_stage ?? "discovery"} onSelect={handleStageSelect} />
          <StackPanel entries={stackEntries} />
        </aside>
      </div>
      {settingsOpen && <SettingsDialog onClose={() => setSettingsOpen(false)} />}
    </main>
  );
}

export default App;
