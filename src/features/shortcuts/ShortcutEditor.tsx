import { type FormEvent, useState } from "react";

import type { Shortcut, ShortcutDraft } from "../../bindings";
import { Button } from "../../components/Button";
import { HotkeyRecorder } from "../../components/HotkeyRecorder";
import { TextField } from "../../components/TextField";
import { he } from "../../i18n/he";
import { pastedText } from "../../lib/describeAction";
import { errorMessage } from "../../lib/errorMessage";
import { useAddShortcut, useUpdateShortcut } from "./useShortcuts";
import "./ShortcutEditor.css";

type ShortcutEditorProps = {
  shortcut: Shortcut | null;
  onClose: () => void;
};

function missingFieldMessage(label: string, hotkey: string | null, text: string): string | null {
  if (label.trim() === "") {
    return he.editor.missingLabel;
  }
  if (hotkey === null) {
    return he.editor.missingHotkey;
  }
  if (text === "") {
    return he.editor.missingText;
  }
  return null;
}

export function ShortcutEditor({ shortcut, onClose }: ShortcutEditorProps) {
  const [label, setLabel] = useState(shortcut?.label ?? "");
  const [hotkey, setHotkey] = useState<string | null>(shortcut?.hotkey ?? null);
  const [text, setText] = useState(pastedText(shortcut?.action));
  const [validationMessage, setValidationMessage] = useState<string | null>(null);
  const addShortcut = useAddShortcut();
  const updateShortcut = useUpdateShortcut();
  const activeMutation = shortcut === null ? addShortcut : updateShortcut;

  function handleSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const missing = missingFieldMessage(label, hotkey, text);
    setValidationMessage(missing);
    if (missing !== null || hotkey === null) {
      return;
    }
    const draft: ShortcutDraft = {
      label: label.trim(),
      hotkey,
      action: { type: "pasteText", text },
    };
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
      <h2 className="shortcut-editor__title">
        {shortcut === null ? he.editor.newTitle : he.editor.editTitle}
      </h2>
      <TextField
        label={he.editor.label}
        value={label}
        placeholder={he.editor.labelPlaceholder}
        onChange={setLabel}
      />
      <HotkeyRecorder label={he.editor.hotkey} hotkey={hotkey} onChange={setHotkey} />
      <TextField label={he.editor.text} value={text} onChange={setText} isMultiline />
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
