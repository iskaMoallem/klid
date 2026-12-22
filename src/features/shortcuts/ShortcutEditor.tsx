import { type FormEvent, useState } from "react";

import type { Shortcut, ShortcutDraft } from "../../bindings";
import { Button } from "../../components/Button";
import { HotkeyRecorder } from "../../components/HotkeyRecorder";
import { TextField } from "../../components/TextField";
import { he } from "../../i18n/he";
import { errorMessage } from "../../lib/errorMessage";
import { ActionFields } from "./actions/ActionFields";
import {
  type ActionType,
  type SupportedAction,
  actionProblem,
  emptyAction,
  isSupported,
} from "./actions/actionTypes";
import { useAddShortcut, useUpdateShortcut } from "./useShortcuts";
import "./ShortcutEditor.css";

type ShortcutEditorProps = {
  shortcut: Shortcut | null;
  actionType: ActionType;
  onClose: () => void;
};

function initialAction(shortcut: Shortcut | null, actionType: ActionType): SupportedAction {
  return shortcut !== null && isSupported(shortcut.action)
    ? shortcut.action
    : emptyAction(actionType);
}

function missingFieldMessage(
  label: string,
  hotkey: string | null,
  action: SupportedAction,
): string | null {
  if (label.trim() === "") {
    return he.editor.missingLabel;
  }
  if (hotkey === null) {
    return he.editor.missingHotkey;
  }
  return actionProblem(action);
}

function editorTitle(shortcut: Shortcut | null, actionType: ActionType): string {
  if (actionType !== "pasteText") {
    return he.tools.editTitle(he.actions.types[actionType]);
  }
  return shortcut === null ? he.editor.newTitle : he.editor.editTitle;
}

export function ShortcutEditor({ shortcut, actionType, onClose }: ShortcutEditorProps) {
  const isTool = actionType !== "pasteText";
  const [label, setLabel] = useState(
    shortcut?.label ?? (isTool ? he.actions.types[actionType] : ""),
  );
  const [hotkey, setHotkey] = useState<string | null>(shortcut?.hotkey ?? null);
  const [action, setAction] = useState(() => initialAction(shortcut, actionType));
  const [validationMessage, setValidationMessage] = useState<string | null>(null);
  const addShortcut = useAddShortcut();
  const updateShortcut = useUpdateShortcut();
  const activeMutation = shortcut === null ? addShortcut : updateShortcut;

  function handleSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const missing = missingFieldMessage(label, hotkey, action);
    setValidationMessage(missing);
    if (missing !== null || hotkey === null) {
      return;
    }
    const draft: ShortcutDraft = { label: label.trim(), hotkey, action };
    const options = { onSuccess: onClose };
    if (shortcut === null) {
      addShortcut.mutate(draft, options);
    } else {
      updateShortcut.mutate({ id: shortcut.id, draft }, options);
    }
  }

  const message =
    validationMessage ?? (activeMutation.isError ? errorMessage(activeMutation.error) : null);

  return (
    <form className="shortcut-editor" onSubmit={handleSubmit}>
      <h2 className="shortcut-editor__title">{editorTitle(shortcut, actionType)}</h2>
      {!isTool && (
        <TextField
          label={he.editor.label}
          value={label}
          placeholder={he.editor.labelPlaceholder}
          onChange={setLabel}
        />
      )}
      <HotkeyRecorder label={he.editor.hotkey} hotkey={hotkey} onChange={setHotkey} />
      <ActionFields action={action} onChange={setAction} />
      {message !== null && (
        <p className="shortcut-editor__error" role="alert">
          {message}
        </p>
      )}
      <div className="shortcut-editor__actions">
        <Button type="submit" variant="primary" disabled={activeMutation.isPending}>
          {he.editor.save}
        </Button>
        <Button onClick={onClose}>{he.editor.cancel}</Button>
      </div>
    </form>
  );
}
