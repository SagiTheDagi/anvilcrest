import type { ChatMessage } from "../../types";

export function MessageBubble({ role, content }: ChatMessage) {
  return (
    <div className={`message-bubble message-bubble--${role}`}>
      <span className="message-bubble__role">{role === "user" ? "You" : "Anvilcrest"}</span>
      <p className="message-bubble__content">{content}</p>
    </div>
  );
}
