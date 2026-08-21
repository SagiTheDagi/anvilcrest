import { invoke } from "@tauri-apps/api/core";
import type { ChatMessage, Mockup, Project, SettingsView, StackEntry } from "../types";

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

export function projectGet(): Promise<Project> {
  return invoke("project_get");
}

export function projectList(): Promise<Project[]> {
  return invoke("project_list");
}

export function projectCreate(name: string): Promise<Project> {
  return invoke("project_create", { name });
}

export function projectSwitch(projectId: string): Promise<Project> {
  return invoke("project_switch", { projectId });
}

export function projectRename(projectId: string, name: string): Promise<void> {
  return invoke("project_rename", { projectId, name });
}

export function projectDelete(projectId: string): Promise<Project> {
  return invoke("project_delete", { projectId });
}

export function projectSetStage(stage: string): Promise<void> {
  return invoke("project_set_stage", { stage });
}

export function stackList(): Promise<StackEntry[]> {
  return invoke("stack_list");
}

export function mockupList(): Promise<Mockup[]> {
  return invoke("mockup_list");
}
