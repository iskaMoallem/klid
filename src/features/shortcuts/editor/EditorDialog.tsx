import { type FormEvent, useState } from "react";

import type { Shortcut, ShortcutDraft } from "../../../bindings";
import { Button } from "../../../components/Button";
import { Dialog } from "../../../components/Dialog";
import { HotkeyRecorder } from "../../../components/HotkeyRecorder";
import { TextField } from "../../../components/TextField";
import { he } from "../../../i18n/he";
import { errorMessage } from "../../../lib/errorMessage";
import { ActionForm } from "../actions/ActionForm";
import {
  type ActionType,
  type SupportedAction,
  actionProblem,
  emptyAction,
  isSupported,
} from "../actions/actionTypes";
import { useAddShortcut, useRemoveShortcut, useUpdateShortcut } from "../useShortcuts";
import { DeleteConfirmation } from "./DeleteConfirmation";
import "./EditorDialog.css";

type EditorDialogProps = {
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
    return he.actions.types[actionType];
  }
  return shortcut === null ? he.editor.newTitle : he.editor.editTitle;
}

export function EditorDialog({ shortcut, actionType, onClose }: EditorDialogProps) {
  const isTool = actionType !== "pasteText";
  const canDelete = shortcut !== null && !isTool;
  const title = editorTitle(shortcut, actionType);
  const [label, setLabel] = useState(shortcut?.label ?? (isTool ? title : ""));
  const [hotkey, setHotkey] = useState<string | null>(shortcut?.hotkey ?? null);
  const [action, setAction] = useState(() => initialAction(shortcut, actionType));
  const [validationMessage, setValidationMessage] = useState<string | null>(null);
  const [isConfirmingDelete, setIsConfirmingDelete] = useState(false);
  const addShortcut = useAddShortcut();
  const updateShortcut = useUpdateShortcut();
  const removeShortcut = useRemoveShortcut();
  const failedMutation = [addShortcut, updateShortcut, removeShortcut].find(
    (mutation) => mutation.isError,
  );
  const isBusy = [addShortcut, updateShortcut, removeShortcut].some(
    (mutation) => mutation.isPending,
  );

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

  function handleDelete() {
    if (shortcut !== null) {
      removeShortcut.mutate(shortcut.id, { onSuccess: onClose });
    }
  }

  const message =
    validationMessage ?? (failedMutation === undefined ? null : errorMessage(failedMutation.error));
  const recorder = <HotkeyRecorder label={he.editor.hotkey} hotkey={hotkey} onChange={setHotkey} />;

  return (
    <Dialog label={title} onClose={onClose}>
      <form className="editor-dialog" onSubmit={handleSubmit}>
        <h2 className="editor-dialog__title">{title}</h2>
        {!isTool && (
          <TextField
            label={he.editor.label}
            value={label}
            placeholder={he.editor.labelPlaceholder}
            onChange={setLabel}
          />
        )}
        {isTool && recorder}
        <ActionForm action={action} onChange={setAction} />
        {!isTool && recorder}
        {message !== null && (
          <p className="editor-dialog__error" role="alert">
            {message}
          </p>
        )}
        {isConfirmingDelete && shortcut !== null ? (
          <DeleteConfirmation
            label={shortcut.label}
            isBusy={isBusy}
            onConfirm={handleDelete}
            onCancel={() => setIsConfirmingDelete(false)}
          />
        ) : (
          <div className="editor-dialog__actions">
            <Button type="submit" variant="primary" disabled={isBusy}>
              {he.editor.save}
            </Button>
            <Button onClick={onClose}>{he.editor.cancel}</Button>
            {canDelete && (
              <Button
                variant="danger-text"
                className="editor-dialog__delete"
                onClick={() => setIsConfirmingDelete(true)}
              >
                {he.editor.delete}
              </Button>
            )}
          </div>
        )}
      </form>
    </Dialog>
  );
}
