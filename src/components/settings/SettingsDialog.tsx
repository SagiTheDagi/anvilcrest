import { useEffect, useState } from "react";
import type { ProviderId, SettingsView } from "../../types";
import {
  secretsSetApiKey,
  secretsTestConnection,
  settingsGet,
  settingsUpdate,
} from "../../lib/tauri-commands";

type TestState = "idle" | "testing" | "ok" | "fail";

export function SettingsDialog({ onClose }: { onClose: () => void }) {
  const [settings, setSettings] = useState<SettingsView | null>(null);
  const [activeProvider, setActiveProvider] = useState<ProviderId>("anthropic");
  const [anthropicModel, setAnthropicModel] = useState("");
  const [openaiModel, setOpenaiModel] = useState("");
  const [ollamaModel, setOllamaModel] = useState("");
  const [ollamaBaseUrl, setOllamaBaseUrl] = useState("");

  const [anthropicKeyInput, setAnthropicKeyInput] = useState("");
  const [openaiKeyInput, setOpenaiKeyInput] = useState("");

  const [testResult, setTestResult] = useState<Record<string, TestState>>({});
  const [saved, setSaved] = useState(false);

  useEffect(() => {
    settingsGet().then((s) => {
      setSettings(s);
      setActiveProvider(s.active_provider as ProviderId);
      setAnthropicModel(s.anthropic_model);
      setOpenaiModel(s.openai_model);
      setOllamaModel(s.ollama_model);
      setOllamaBaseUrl(s.ollama_base_url);
    });
  }, []);

  async function refreshSettings() {
    const s = await settingsGet();
    setSettings(s);
  }

  async function handleSave() {
    await settingsUpdate({
      activeProvider,
      anthropicModel,
      openaiModel,
      ollamaModel,
      ollamaBaseUrl,
    });
    setSaved(true);
    setTimeout(() => setSaved(false), 1500);
  }

  async function handleSaveKey(provider: "anthropic" | "openai") {
    const value = provider === "anthropic" ? anthropicKeyInput : openaiKeyInput;
    if (!value.trim()) return;
    await secretsSetApiKey(provider, value.trim());
    if (provider === "anthropic") setAnthropicKeyInput("");
    else setOpenaiKeyInput("");
    await refreshSettings();
  }

  async function handleTest(provider: ProviderId) {
    setTestResult((prev) => ({ ...prev, [provider]: "testing" }));
    try {
      const ok = await secretsTestConnection(provider);
      setTestResult((prev) => ({ ...prev, [provider]: ok ? "ok" : "fail" }));
    } catch {
      setTestResult((prev) => ({ ...prev, [provider]: "fail" }));
    }
  }

  if (!settings) return null;

  return (
    <div className="settings-overlay" onClick={onClose}>
      <div className="settings-dialog" onClick={(e) => e.stopPropagation()}>
        <header className="settings-dialog__header">
          <h2>Settings</h2>
          <button className="settings-dialog__close" onClick={onClose} aria-label="Close">
            ×
          </button>
        </header>

        <label className="settings-field">
          Active provider
          <select
            value={activeProvider}
            onChange={(e) => setActiveProvider(e.target.value as ProviderId)}
          >
            <option value="anthropic">Anthropic</option>
            <option value="openai">OpenAI</option>
            <option value="ollama">Ollama (local)</option>
          </select>
        </label>

        <fieldset className="settings-provider" aria-label="Anthropic">
          <div className="settings-provider__header">
            <span className="settings-provider__title">Anthropic</span>
            <TestBadge state={testResult.anthropic} okLabel="Connected" />
          </div>
          <label className="settings-field">
            Model
            <input value={anthropicModel} onChange={(e) => setAnthropicModel(e.target.value)} />
          </label>
          <div className="settings-key-row">
            <input
              type="password"
              placeholder={settings.has_anthropic_key ? "••••••••" : "API key"}
              value={anthropicKeyInput}
              onChange={(e) => setAnthropicKeyInput(e.target.value)}
            />
            <button type="button" onClick={() => handleSaveKey("anthropic")}>
              Save key
            </button>
            <button type="button" onClick={() => handleTest("anthropic")}>
              Test
            </button>
          </div>
        </fieldset>

        <fieldset className="settings-provider" aria-label="OpenAI">
          <div className="settings-provider__header">
            <span className="settings-provider__title">OpenAI</span>
            <TestBadge state={testResult.openai} okLabel="Connected" />
          </div>
          <label className="settings-field">
            Model
            <input value={openaiModel} onChange={(e) => setOpenaiModel(e.target.value)} />
          </label>
          <div className="settings-key-row">
            <input
              type="password"
              placeholder={settings.has_openai_key ? "••••••••" : "API key"}
              value={openaiKeyInput}
              onChange={(e) => setOpenaiKeyInput(e.target.value)}
            />
            <button type="button" onClick={() => handleSaveKey("openai")}>
              Save key
            </button>
            <button type="button" onClick={() => handleTest("openai")}>
              Test
            </button>
          </div>
        </fieldset>

        <fieldset className="settings-provider" aria-label="Ollama (local)">
          <div className="settings-provider__header">
            <span className="settings-provider__title">Ollama (local)</span>
            <TestBadge state={testResult.ollama} okLabel="Reachable" />
          </div>
          <label className="settings-field">
            Model
            <input value={ollamaModel} onChange={(e) => setOllamaModel(e.target.value)} />
          </label>
          <label className="settings-field">
            Base URL
            <input value={ollamaBaseUrl} onChange={(e) => setOllamaBaseUrl(e.target.value)} />
          </label>
          <div className="settings-key-row">
            <button type="button" onClick={() => handleTest("ollama")}>
              Test
            </button>
          </div>
        </fieldset>

        <p className="settings-note">
          API keys are encrypted at rest on this device, not stored in your system keyring.
        </p>

        <footer className="settings-dialog__footer">
          <button type="button" className="settings-save" onClick={handleSave}>
            {saved ? "Saved" : "Save settings"}
          </button>
        </footer>
      </div>
    </div>
  );
}

function TestBadge({ state, okLabel }: { state: TestState | undefined; okLabel: string }) {
  const resolved = state ?? "idle";
  if (resolved === "idle") return null;
  return (
    <span className={`settings-test-result settings-test-result--${resolved}`}>
      {resolved === "testing" && "Testing…"}
      {resolved === "ok" && okLabel}
      {resolved === "fail" && "Failed"}
    </span>
  );
}
