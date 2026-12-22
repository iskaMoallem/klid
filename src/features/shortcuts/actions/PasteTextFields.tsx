import { TextField } from "../../../components/TextField";
import { he } from "../../../i18n/he";
import type { ActionFormProps } from "./actionForms";

export function PasteTextFields({ action, onChange }: ActionFormProps<"pasteText">) {
  return (
    <TextField
      label={he.editor.text}
      value={action.text}
      onChange={(text) => onChange({ ...action, text })}
      isMultiline
    />
  );
}
