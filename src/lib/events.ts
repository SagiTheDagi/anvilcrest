import { listen, type UnlistenFn } from "@tauri-apps/api/event";

export function onStreamDelta(cb: (delta: string) => void): Promise<UnlistenFn> {
  return listen<string>("chat:stream", (event) => cb(event.payload));
}

export function onStreamEnd(cb: () => void): Promise<UnlistenFn> {
  return listen("chat:stream:end", () => cb());
}

export function onStreamError(cb: (message: string) => void): Promise<UnlistenFn> {
  return listen<string>("chat:stream:error", (event) => cb(event.payload));
}
