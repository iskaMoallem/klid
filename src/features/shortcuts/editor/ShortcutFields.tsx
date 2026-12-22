import { HotkeyRecorder } from "../../../components/HotkeyRecorder";
import { TextField } from "../../../components/TextField";
import { he } from "../../../i18n/he";
import { ActionForm } from "../actions/ActionForm";
import type { ShortcutDraftState } from "./useShortcutDraft";

type ShortcutFieldsProps = {
  draft: ShortcutDraftState;
};

export function ShortcutFields({ draft }: ShortcutFieldsProps) {
  const recorder = (
    <HotkeyRecorder label={he.editor.hotkey} hotkey={draft.hotkey} onChange={draft.setHotkey} />
  );
  return (
    <>
      {!draft.isTool && (
        <TextField
          label={he.editor.label}
          value={draft.label}
          placeholder={he.editor.labelPlaceholder}
          onChange={draft.setLabel}
        />
      )}
      {draft.isTool && recorder}
      <ActionForm action={draft.action} onChange={draft.setAction} />
      {!draft.isTool && recorder}
    </>
  );
}
