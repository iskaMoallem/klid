import { Switch } from "../../../components/Switch";
import { he } from "../../../i18n/he";
import type { ActionOf } from "./actionTypes";
import "./FixLayoutFields.css";

type FixLayoutFieldsProps = {
  action: ActionOf<"fixLayout">;
  onChange: (action: ActionOf<"fixLayout">) => void;
};

export function FixLayoutFields({ action, onChange }: FixLayoutFieldsProps) {
  return (
    <div className="fix-layout-fields">
      <p className="fix-layout-fields__hint">{he.actions.fixLayoutHint}</p>
      <label className="fix-layout-fields__option">
        <Switch
          label={he.actions.switchLanguage}
          isChecked={action.switchLanguage}
          onChange={(switchLanguage) => onChange({ ...action, switchLanguage })}
        />
        <span>{he.actions.switchLanguage}</span>
      </label>
    </div>
  );
}
