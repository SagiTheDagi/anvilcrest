# Anvilcrest

A native KDE Plasma desktop app for designing a product or feature from scratch through a
guided, LLM-powered chat: discovery → requirements → tech stack → a first-pass UI mockup →
summary. Built with Tauri (Rust) + React, runs entirely locally against your own choice of
Anthropic, OpenAI, or a local Ollama model.

## Features

- **Guided design flow** — a visible stage stepper (Discovery, Requirements, Stack, UI Design,
  Summary) with a stage-aware system prompt, and dismissible suggestions when the assistant
  thinks it's time to move on.
- **Stack panel** — technology decisions get recorded automatically as you confirm them in
  conversation, grouped by category.
- **UI mockups** — during the UI Design stage, the assistant can generate a self-contained
  HTML/CSS wireframe, sanitized and rendered inline in a sandboxed, scriptless preview panel.
- **Multiple conversations** — create, rename, switch between, and delete separate design
  projects from the switcher in the header.
- **Multi-provider** — Anthropic, OpenAI, or a local Ollama endpoint, configurable in Settings.
  API keys are encrypted at rest on disk (not in your system keyring — see Settings for the
  tradeoff).
- **Local-first** — all conversation history, stack decisions, and mockups persist in a local
  SQLite database; nothing leaves your machine except requests to whichever LLM provider you
  configure.

## Prerequisites (Fedora)

- Rust (via [rustup](https://rustup.rs))
- Node.js + npm
- Tauri's system dependencies:

  ```bash
  sudo dnf install -y webkit2gtk4.1-devel openssl-devel curl wget file \
    libappindicator-gtk3-devel librsvg2-devel patchelf gcc-c++
  sudo dnf group install -y "c-development"
  ```

## Development

```bash
npm install
npm run tauri dev
```

If the window fails to open on a Wayland session with a `Gdk-Message: Error 71 (Protocol error)`,
launch with the WebKit DMA-BUF renderer disabled:

```bash
WEBKIT_DISABLE_DMABUF_RENDERER=1 npm run tauri dev
```

On first run, open **Settings** and add an API key for at least one provider (or point the
Ollama field at a local `ollama serve` instance) before starting a conversation.

## Building

```bash
npm run tauri build
```

## Project layout

```
src/                React frontend (Vite)
  components/       chat, stepper, stack, mockup, projects, settings panels
  lib/               Tauri command wrappers, event listeners, shared constants
src-tauri/src/
  commands/          Tauri command handlers (one module per feature area)
  llm/               provider trait + Anthropic/OpenAI/Ollama implementations
  db/                SQLite pool, migrations, and per-table repositories
  stage/             stage enum and system-prompt templates
  tools/             LLM tool definitions (stack entries, mockups) + HTML sanitizer
  secrets/           AES-256-GCM encryption for stored API keys
```

## License

GPL-3.0 — see [LICENSE](LICENSE).
