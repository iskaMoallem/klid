import type { FormEvent } from "react";

import { Button } from "../../components/Button";
import { he } from "../../i18n/he";
import { errorMessage } from "../../lib/errorMessage";
import { ShortcutFields } from "../shortcuts/editor/ShortcutFields";
import { useShortcutDraft } from "../shortcuts/editor/useShortcutDraft";
import { useAddShortcut } from "../shortcuts/useShortcuts";

type FirstShortcutStepProps = {
  onNext: () => void;
};

export function FirstShortcutStep({ onNext }: FirstShortcutStepProps) {
  const draft = useShortcutDraft(null, "pasteText");
  const addShortcut = useAddShortcut();
  const message =
    draft.validationMessage ?? (addShortcut.isError ? errorMessage(addShortcut.error) : null);

  function handleSubmit(event: FormEvent) {
    event.preventDefault();
    const shortcutDraft = draft.toDraft();
    if (shortcutDraft !== null) {
      addShortcut.mutate(shortcutDraft, { onSuccess: onNext });
    }
  }

  return (
    <form className="welcome__form" onSubmit={handleSubmit}>
      <h1 className="welcome__title">{he.welcome.firstShortcutTitle}</h1>
      <ShortcutFields draft={draft} />
      {message !== null && (
        <p className="welcome__error" role="alert">
          {message}
        </p>
      )}
      <div className="welcome__actions">
        <Button type="submit" variant="primary" disabled={addShortcut.isPending}>
          {he.editor.save}
        </Button>
        <Button onClick={onNext}>{he.welcome.skip}</Button>
      </div>
    </form>
  );
}
