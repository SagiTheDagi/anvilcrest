import { invoke } from "@tauri-apps/api/core";
import type { ChatMessage, SettingsView } from "../types";

export function chatGetHistory(): Promise<ChatMessage[]> {
  return invoke("chat_get_history");
}

export function chatStartStream(message: string): Promise<void> {
  return invoke("chat_start_stream", { message });
}

export function chatCancelStream(): Promise<void> {
  return invoke("chat_cancel_stream");
}

export function settingsGet(): Promise<SettingsView> {
  return invoke("settings_get");
}

export function settingsUpdate(payload: {
  activeProvider: string;
  anthropicModel: string;
  openaiModel: string;
  ollamaModel: string;
  ollamaBaseUrl: string;
}): Promise<void> {
  return invoke("settings_update", payload);
}

export function secretsSetApiKey(provider: string, apiKey: string): Promise<void> {
  return invoke("secrets_set_api_key", { provider, apiKey });
}

export function secretsTestConnection(provider: string): Promise<boolean> {
  return invoke("secrets_test_connection", { provider });
}
