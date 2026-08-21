import { useEffect, useRef, useState } from "react";
import type { ChatMessage, Mockup, StackUpdatePayload, StageSuggestion } from "../../types";
import { chatGetHistory, chatStartStream, projectSetStage } from "../../lib/tauri-commands";
import {
  onStreamDelta,
  onStreamEnd,
  onStreamError,
  onStageSuggested,
  onStackUpdated,
  onMockupCreated,
} from "../../lib/events";
import { stageLabel } from "../../lib/stages";
import { MessageList } from "./MessageList";
import { ChatInput } from "./ChatInput";

export function ChatPanel({ onStageChange }: { onStageChange: (stage: string) => void }) {
  const [messages, setMessages] = useState<ChatMessage[]>([]);
  const [pending, setPending] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [suggestion, setSuggestion] = useState<StageSuggestion | null>(null);

  const streamingRef = useRef(false);
  const pendingTextRef = useRef("");
  const rafRef = useRef<number | null>(null);
  // Fallback for turns where the model only calls a tool and writes no reply
  // text — without this the turn would look like it silently did nothing.
  const turnStackUpdatesRef = useRef<StackUpdatePayload[]>([]);
  const turnMockupsRef = useRef<Mockup[]>([]);

  useEffect(() => {
    chatGetHistory()
      .then(setMessages)
      .catch((err) => setError(String(err)));

    function flush() {
      rafRef.current = null;
      const chunk = pendingTextRef.current;
      pendingTextRef.current = "";
      if (!chunk) return;
      setMessages((prev) => {
        if (streamingRef.current && prev.length > 0 && prev[prev.length - 1].role === "assistant") {
          const updated = [...prev];
          const last = updated[updated.length - 1];
          updated[updated.length - 1] = { ...last, content: last.content + chunk };
          return updated;
        }
        streamingRef.current = true;
        return [...prev, { role: "assistant", content: chunk }];
      });
    }

    const unlistenDelta = onStreamDelta((delta) => {
      pendingTextRef.current += delta;
      if (rafRef.current === null) {
        rafRef.current = requestAnimationFrame(flush);
      }
    });

    const unlistenEnd = onStreamEnd(({ stop_reason }) => {
      flush();
      if (!streamingRef.current) {
        const notes: string[] = [];
        if (turnStackUpdatesRef.current.length > 0) {
          const summary = turnStackUpdatesRef.current
            .map((entry) => `${entry.label} (${entry.category})`)
            .join(", ");
          notes.push(`Updated Stack: ${summary}.`);
        }
        if (turnMockupsRef.current.length > 0) {
          const summary = turnMockupsRef.current.map((m) => m.title).join(", ");
          notes.push(`Created mockup: ${summary}.`);
        }
        let content: string;
        if (notes.length > 0) {
          content = notes.join(" ");
        } else if (stop_reason === "max_tokens") {
          content =
            "(The reply ran out of length before it could finish — try asking for something more focused, or breaking the request into smaller steps.)";
        } else {
          content = "(No response came back for that message — try rephrasing or resending.)";
        }
        setMessages((prev) => [...prev, { role: "assistant", content }]);
      }
      streamingRef.current = false;
      turnStackUpdatesRef.current = [];
      turnMockupsRef.current = [];
      setPending(false);
    });

    const unlistenStack = onStackUpdated((entry) => {
      turnStackUpdatesRef.current.push(entry);
    });

    const unlistenMockup = onMockupCreated((mockup) => {
      turnMockupsRef.current.push(mockup);
    });

    const unlistenError = onStreamError((message) => {
      flush();
      streamingRef.current = false;
      setPending(false);
      setError(message);
    });

    const unlistenStage = onStageSuggested((s) => setSuggestion(s));

    return () => {
      unlistenDelta.then((fn) => fn());
      unlistenEnd.then((fn) => fn());
      unlistenError.then((fn) => fn());
      unlistenStage.then((fn) => fn());
      unlistenStack.then((fn) => fn());
      unlistenMockup.then((fn) => fn());
      if (rafRef.current !== null) cancelAnimationFrame(rafRef.current);
    };
  }, []);

  async function handleSend(content: string) {
    setError(null);
    streamingRef.current = false;
    turnStackUpdatesRef.current = [];
    turnMockupsRef.current = [];
    setMessages((prev) => [...prev, { role: "user", content }]);
    setPending(true);
    try {
      await chatStartStream(content);
    } catch (err) {
      setError(String(err));
      setPending(false);
    }
  }

  async function acceptSuggestion() {
    if (!suggestion) return;
    await projectSetStage(suggestion.next_stage);
    onStageChange(suggestion.next_stage);
    setSuggestion(null);
  }

  return (
    <section className="chat-panel">
      <MessageList messages={messages} />
      {pending && <p className="chat-panel__pending">Thinking…</p>}
      {error && <p className="chat-panel__error">{error}</p>}
      {suggestion && (
        <div className="stage-chip">
          <span>
            Move to <strong>{stageLabel(suggestion.next_stage)}</strong>? {suggestion.rationale}
          </span>
          <div className="stage-chip__actions">
            <button type="button" onClick={acceptSuggestion}>
              Continue
            </button>
            <button type="button" onClick={() => setSuggestion(null)}>
              Dismiss
            </button>
          </div>
        </div>
      )}
      <ChatInput disabled={pending} onSend={handleSend} />
    </section>
  );
}
