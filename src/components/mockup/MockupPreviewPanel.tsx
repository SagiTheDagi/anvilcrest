import { useEffect, useState } from "react";
import type { Mockup } from "../../types";

export function MockupPreviewPanel({ mockups }: { mockups: Mockup[] }) {
  const [selectedId, setSelectedId] = useState<string | null>(null);

  useEffect(() => {
    if (mockups.length === 0) {
      setSelectedId(null);
      return;
    }
    setSelectedId((prev) =>
      prev && mockups.some((m) => m.id === prev) ? prev : mockups[mockups.length - 1].id,
    );
  }, [mockups]);

  if (mockups.length === 0) {
    return null;
  }

  const selected = mockups.find((m) => m.id === selectedId) ?? mockups[mockups.length - 1];

  return (
    <section className="mockup-panel">
      <div className="mockup-panel__tabs">
        {mockups.map((m) => (
          <button
            key={m.id}
            type="button"
            className={`mockup-panel__tab ${
              m.id === selected.id ? "mockup-panel__tab--active" : ""
            }`}
            onClick={() => setSelectedId(m.id)}
          >
            {m.title}
          </button>
        ))}
      </div>
      {/* No allow-scripts: this is LLM-generated content, treated as untrusted.
          A static wireframe has no legitimate need to execute script, so it's
          simply not granted rather than sandboxed against while allowed. */}
      <iframe
        key={selected.id}
        className="mockup-panel__frame"
        srcDoc={selected.html}
        sandbox="allow-same-origin"
        referrerPolicy="no-referrer"
        title={selected.title}
      />
    </section>
  );
}
