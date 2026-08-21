import { useState } from "react";
import { ChatPanel } from "./components/chat/ChatPanel";
import { SettingsDialog } from "./components/settings/SettingsDialog";
import "./App.css";

function App() {
  const [settingsOpen, setSettingsOpen] = useState(false);

  return (
    <main className="app-shell">
      <header className="app-shell__header">
        <h1>Anvilcrest</h1>
        <button className="app-shell__settings-btn" onClick={() => setSettingsOpen(true)}>
          Settings
        </button>
      </header>
      <ChatPanel />
      {settingsOpen && <SettingsDialog onClose={() => setSettingsOpen(false)} />}
    </main>
  );
}

export default App;
