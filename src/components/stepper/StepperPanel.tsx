import { STAGES } from "../../lib/stages";
import type { StageId } from "../../types";

export function StepperPanel({
  currentStage,
  onSelect,
}: {
  currentStage: string;
  onSelect: (stage: StageId) => void;
}) {
  return (
    <nav className="stepper-panel">
      {STAGES.map((stage, index) => (
        <button
          key={stage.id}
          type="button"
          className={`stepper-panel__step ${
            stage.id === currentStage ? "stepper-panel__step--active" : ""
          }`}
          onClick={() => onSelect(stage.id)}
        >
          <span className="stepper-panel__index">{index + 1}</span>
          {stage.label}
        </button>
      ))}
    </nav>
  );
}
