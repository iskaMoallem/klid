import type { SystemShortcutName } from "../../../bindings";
import { Button } from "../../../components/Button";
import { he } from "../../../i18n/he";

type OverrideQuestionProps = {
  name: SystemShortcutName;
  onConfirm: () => void;
  onDecline: () => void;
};

export function OverrideQuestion({ name, onConfirm, onDecline }: OverrideQuestionProps) {
  return (
    <div className="shortcut-fields__question" role="group">
      <p className="shortcut-fields__question-text">
        {he.overrides.question(he.overrides.names[name])}
      </p>
      <div className="shortcut-fields__question-actions">
        <Button variant="primary" onClick={onConfirm}>
          {he.overrides.confirm}
        </Button>
        <Button onClick={onDecline}>{he.overrides.decline}</Button>
      </div>
    </div>
  );
}
