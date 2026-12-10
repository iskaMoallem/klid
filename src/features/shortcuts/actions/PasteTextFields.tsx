import { TextField } from "../../../components/TextField";
import { he } from "../../../i18n/he";
import type { ActionOf } from "./actionTypes";

type PasteTextFieldsProps = {
  action: ActionOf<"pasteText">;
  onChange: (action: ActionOf<"pasteText">) => void;
};

export function PasteTextFields({ action, onChange }: PasteTextFieldsProps) {
  return (
    <TextField
      label={he.editor.text}
      value={action.text}
      onChange={(text) => onChange({ ...action, text })}
      isMultiline
    />
  );
}
