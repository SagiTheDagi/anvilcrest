import type { StackEntry } from "../../types";
import { StackEntryCard } from "./StackEntryCard";

export function StackPanel({ entries }: { entries: StackEntry[] }) {
  if (entries.length === 0) {
    return (
      <div className="stack-panel">
        <p className="stack-panel__empty">No stack decisions recorded yet.</p>
      </div>
    );
  }

  const grouped: Record<string, StackEntry[]> = {};
  for (const entry of entries) {
    (grouped[entry.category] ??= []).push(entry);
  }

  return (
    <div className="stack-panel">
      {Object.entries(grouped).map(([category, items]) => (
        <div key={category} className="stack-panel__group">
          <h4 className="stack-panel__category">{category}</h4>
          {items.map((entry) => (
            <StackEntryCard key={entry.id} entry={entry} />
          ))}
        </div>
      ))}
    </div>
  );
}
