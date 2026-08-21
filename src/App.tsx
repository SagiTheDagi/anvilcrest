import { ChatPanel } from "./components/chat/ChatPanel";
import "./App.css";

function App() {
  return (
    <main className="app-shell">
      <header className="app-shell__header">
        <h1>Anvilcrest</h1>
      </header>
      <ChatPanel />
    </main>
  );
}

export default App;
