import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { Mockup, StackUpdatePayload, StageSuggestion } from "../types";

export function onStreamDelta(cb: (delta: string) => void): Promise<UnlistenFn> {
  return listen<string>("chat:stream", (event) => cb(event.payload));
}

export interface StreamEndPayload {
  stop_reason: string | null;
}

export function onStreamEnd(cb: (payload: StreamEndPayload) => void): Promise<UnlistenFn> {
  return listen<StreamEndPayload>("chat:stream:end", (event) => cb(event.payload));
}

export function onStreamError(cb: (message: string) => void): Promise<UnlistenFn> {
  return listen<string>("chat:stream:error", (event) => cb(event.payload));
}

export function onStackUpdated(cb: (entry: StackUpdatePayload) => void): Promise<UnlistenFn> {
  return listen<StackUpdatePayload>("stack:updated", (event) => cb(event.payload));
}

export function onStageSuggested(cb: (suggestion: StageSuggestion) => void): Promise<UnlistenFn> {
  return listen<StageSuggestion>("stage:suggested", (event) => cb(event.payload));
}

export function onMockupCreated(cb: (mockup: Mockup) => void): Promise<UnlistenFn> {
  return listen<Mockup>("mockup:created", (event) => cb(event.payload));
}
