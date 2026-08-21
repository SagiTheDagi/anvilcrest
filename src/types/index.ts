export interface ChatMessage {
  role: "user" | "assistant";
  content: string;
}

export type ProviderId = "anthropic" | "openai" | "ollama";

export interface SettingsView {
  active_provider: string;
  anthropic_model: string;
  openai_model: string;
  ollama_model: string;
  ollama_base_url: string;
  has_anthropic_key: boolean;
  has_openai_key: boolean;
}

export type StageId = "discovery" | "requirements" | "stack" | "ui_design" | "summary";

export interface Project {
  id: string;
  name: string;
  current_stage: string;
}

export interface StackEntry {
  id: string;
  category: string;
  label: string;
  detail: string | null;
  status: string;
}

export interface StageSuggestion {
  next_stage: string;
  rationale: string;
}

export interface StackUpdatePayload {
  category: string;
  label: string;
}

export interface Mockup {
  id: string;
  title: string;
  html: string;
  created_at: number;
}
