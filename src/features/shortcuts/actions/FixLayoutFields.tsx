import { Switch } from "../../../components/Switch";
import { he } from "../../../i18n/he";
import type { ActionFormProps } from "./actionForms";
import "./FixLayoutFields.css";

export function FixLayoutFields({ action, onChange }: ActionFormProps<"fixLayout">) {
  return (
    <div className="fix-layout-fields">
      <div className="fix-layout-fields__text">
        <span>{he.actions.switchLanguage}</span>
        <span className="fix-layout-fields__hint">{he.actions.switchLanguageHint}</span>
      </div>
      <Switch
        label={he.actions.switchLanguage}
        isChecked={action.switchLanguage}
        onChange={(switchLanguage) => onChange({ ...action, switchLanguage })}
      />
    </div>
  );
}
