import { type FormEvent, useState } from "react";

import type { Shortcut } from "../../../bindings";
import { Button } from "../../../components/Button";
import { Dialog } from "../../../components/Dialog";
import { he } from "../../../i18n/he";
import { errorMessage } from "../../../lib/errorMessage";
import type { ActionType } from "../actions/actionTypes";
import { useAddShortcut, useRemoveShortcut, useUpdateShortcut } from "../useShortcuts";
import { DeleteConfirmation } from "./DeleteConfirmation";
import { ShortcutFields } from "./ShortcutFields";
import { useShortcutDraft } from "./useShortcutDraft";
import "./EditorDialog.css";

type EditorDialogProps = {
  shortcut: Shortcut | null;
  actionType: ActionType;
  onClose: () => void;
};

function editorTitle(shortcut: Shortcut | null, actionType: ActionType): string {
  if (actionType !== "pasteText") {
    return he.actions.types[actionType];
  }
  return shortcut === null ? he.editor.newTitle : he.editor.editTitle;
}

export function EditorDialog({ shortcut, actionType, onClose }: EditorDialogProps) {
  const draft = useShortcutDraft(shortcut, actionType);
  const canDelete = shortcut !== null && !draft.isTool;
  const title = editorTitle(shortcut, actionType);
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
    const shortcutDraft = draft.toDraft();
    if (shortcutDraft === null) {
      return;
    }
    const options = { onSuccess: onClose };
    if (shortcut === null) {
      addShortcut.mutate(shortcutDraft, options);
    } else {
      updateShortcut.mutate({ id: shortcut.id, draft: shortcutDraft }, options);
    }
  }

  function handleDelete() {
    if (shortcut !== null) {
      removeShortcut.mutate(shortcut.id, { onSuccess: onClose });
    }
  }

  const message =
    draft.validationMessage ??
    (failedMutation === undefined ? null : errorMessage(failedMutation.error));

  return (
    <Dialog label={title} onClose={onClose}>
      <form className="editor-dialog" onSubmit={handleSubmit}>
        <h2 className="editor-dialog__title">{title}</h2>
        <ShortcutFields draft={draft} />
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
