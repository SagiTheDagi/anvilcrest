import { invoke } from "@tauri-apps/api/core";

export function chatSend(message: string): Promise<string> {
  return invoke("chat_send", { message });
}
