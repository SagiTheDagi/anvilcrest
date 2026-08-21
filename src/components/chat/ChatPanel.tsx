import { useState } from "react";
import type { ChatMessage } from "../../types";
import { chatSend } from "../../lib/tauri-commands";
import { MessageList } from "./MessageList";
import { ChatInput } from "./ChatInput";

export function ChatPanel() {
  const [messages, setMessages] = useState<ChatMessage[]>([]);
  const [pending, setPending] = useState(false);
  const [error, setError] = useState<string | null>(null);

  async function handleSend(content: string) {
    setError(null);
    setMessages((prev) => [...prev, { role: "user", content }]);
    setPending(true);
    try {
      const reply = await chatSend(content);
      setMessages((prev) => [...prev, { role: "assistant", content: reply }]);
    } catch (err) {
      setError(String(err));
    } finally {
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
