import { useEffect, useRef } from "react";
import type { ChatMessage } from "../../types";
import { MessageBubble } from "./MessageBubble";

// How close to the bottom (in px) counts as "still following along" — beyond
// this, a scroll is treated as the user deliberately reading back up.
const NEAR_BOTTOM_THRESHOLD_PX = 48;

export function MessageList({ messages }: { messages: ChatMessage[] }) {
  const containerRef = useRef<HTMLDivElement>(null);
  // Paused by a manual scroll-up; only a new message bubble (not more text
  // streaming into the current one) lifts the pause.
  const pausedRef = useRef(false);
  const lastCountRef = useRef(messages.length);

  useEffect(() => {
    const el = containerRef.current;
    if (!el) return;

    if (messages.length !== lastCountRef.current) {
      lastCountRef.current = messages.length;
      pausedRef.current = false;
    }

    if (!pausedRef.current) {
      el.scrollTop = el.scrollHeight;
    }
  }, [messages]);

  function handleScroll() {
    const el = containerRef.current;
    if (!el) return;
    const distanceFromBottom = el.scrollHeight - el.scrollTop - el.clientHeight;
    pausedRef.current = distanceFromBottom > NEAR_BOTTOM_THRESHOLD_PX;
  }

  if (messages.length === 0) {
    return (
      <div className="message-list message-list--empty">
        <p>Tell me what you're building, and I'll guide you through designing it.</p>
      </div>
    );
  }

  return (
    <div className="message-list" ref={containerRef} onScroll={handleScroll}>
      {messages.map((message, index) => (
        <MessageBubble key={index} role={message.role} content={message.content} />
      ))}
    </div>
  );
}
