import { useEffect, useRef, useState } from "react";
import type { ChatMessage } from "../../types";
import { chatGetHistory, chatStartStream } from "../../lib/tauri-commands";
import { onStreamDelta, onStreamEnd, onStreamError } from "../../lib/events";
import { MessageList } from "./MessageList";
import { ChatInput } from "./ChatInput";

export function ChatPanel() {
  const [messages, setMessages] = useState<ChatMessage[]>([]);
  const [pending, setPending] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const streamingRef = useRef(false);
  const pendingTextRef = useRef("");
  const rafRef = useRef<number | null>(null);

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

    const unlistenEnd = onStreamEnd(() => {
      flush();
      streamingRef.current = false;
      setPending(false);
    });

    const unlistenError = onStreamError((message) => {
      flush();
      streamingRef.current = false;
      setPending(false);
      setError(message);
    });

    return () => {
      unlistenDelta.then((fn) => fn());
      unlistenEnd.then((fn) => fn());
      unlistenError.then((fn) => fn());
      if (rafRef.current !== null) cancelAnimationFrame(rafRef.current);
    };
  }, []);

  async function handleSend(content: string) {
    setError(null);
    streamingRef.current = false;
    setMessages((prev) => [...prev, { role: "user", content }]);
    setPending(true);
    try {
      await chatStartStream(content);
    } catch (err) {
      setError(String(err));
      setPending(false);
    }
  }

  return (
    <section className="chat-panel">
      <MessageList messages={messages} />
      {pending && <p className="chat-panel__pending">Thinking…</p>}
      {error && <p className="chat-panel__error">{error}</p>}
      <ChatInput disabled={pending} onSend={handleSend} />
    </section>
  );
}
