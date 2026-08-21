import { useState } from "react";

export function ChatInput({
  disabled,
  onSend,
}: {
  disabled: boolean;
  onSend: (message: string) => void;
}) {
  const [value, setValue] = useState("");

  function submit() {
    const trimmed = value.trim();
    if (!trimmed || disabled) return;
    onSend(trimmed);
    setValue("");
  }

  return (
    <form
      className="chat-input"
      onSubmit={(e) => {
        e.preventDefault();
        submit();
      }}
    >
      <input
        className="chat-input__field"
        value={value}
        disabled={disabled}
        placeholder="Describe your product or feature..."
        onChange={(e) => setValue(e.currentTarget.value)}
      />
      <button className="chat-input__send" type="submit" disabled={disabled || !value.trim()}>
        Send
      </button>
    </form>
  );
}
