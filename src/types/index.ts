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
