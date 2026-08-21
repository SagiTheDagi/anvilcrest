import type { StackEntry } from "../../types";

export function StackEntryCard({ entry }: { entry: StackEntry }) {
  return (
    <div className="stack-entry">
      <span className="stack-entry__label">{entry.label}</span>
      {entry.detail && <span className="stack-entry__detail">{entry.detail}</span>}
    </div>
  );
}
