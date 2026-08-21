import type { StageId } from "../types";

export const STAGES: { id: StageId; label: string }[] = [
  { id: "discovery", label: "Discovery" },
  { id: "requirements", label: "Requirements" },
  { id: "stack", label: "Stack" },
  { id: "ui_design", label: "UI Design" },
  { id: "summary", label: "Summary" },
];

export function stageLabel(id: string): string {
  return STAGES.find((s) => s.id === id)?.label ?? id;
}
