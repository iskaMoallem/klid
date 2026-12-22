import { HotkeyRecorder } from "../../../components/HotkeyRecorder";
import { TextField } from "../../../components/TextField";
import { he } from "../../../i18n/he";
import { ActionForm } from "../actions/ActionForm";
import { OverrideQuestion } from "./OverrideQuestion";
import type { ShortcutDraftState } from "./useShortcutDraft";
import "./ShortcutFields.css";

type ShortcutFieldsProps = {
  draft: ShortcutDraftState;
};

function HotkeyField({ draft }: ShortcutFieldsProps) {
  return (
    <div className="shortcut-fields__hotkey">
      <HotkeyRecorder
        label={he.editor.hotkey}
        hotkey={draft.hotkey}
        onChange={draft.recordHotkey}
      />
      {draft.pendingOverride !== null && (
        <OverrideQuestion
          name={draft.pendingOverride}
          onConfirm={draft.confirmOverride}
          onDecline={draft.declineOverride}
        />
      )}
      {draft.overriddenName !== null && (
        <p className="shortcut-fields__note">
          {he.overrides.chosen(he.overrides.names[draft.overriddenName])}
        </p>
      )}
      {draft.hotkeyProblem !== null && (
        <p className="shortcut-fields__problem" role="alert">
          {draft.hotkeyProblem}
        </p>
      )}
    </div>
  );
}

export function ShortcutFields({ draft }: ShortcutFieldsProps) {
  const hotkeyField = <HotkeyField draft={draft} />;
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
      {draft.isTool && hotkeyField}
      <ActionForm action={draft.action} onChange={draft.setAction} />
      {!draft.isTool && hotkeyField}
    </>
  );
}
