import { useState } from "react";

import type { AppError, Shortcut } from "../../bindings";
import { Button } from "../../components/Button";
import { Switch } from "../../components/Switch";
import { he } from "../../i18n/he";
import { errorMessage } from "../../lib/errorMessage";
import { formatHotkey } from "../../lib/formatHotkey";
import { describeAction } from "./actions/describeAction";
import { useRemoveShortcut, useSetShortcutEnabled } from "./useShortcuts";

type ShortcutRowProps = {
  shortcut: Shortcut;
  failure: AppError | null;
  onEdit: (shortcut: Shortcut) => void;
};

export function ShortcutRow({ shortcut, failure, onEdit }: ShortcutRowProps) {
  const [isConfirmingRemoval, setIsConfirmingRemoval] = useState(false);
  const setEnabled = useSetShortcutEnabled();
  const removeShortcut = useRemoveShortcut();
  const description = describeAction(shortcut.action);
  const failedMutation = [setEnabled, removeShortcut].find((mutation) => mutation.isError);

  return (
    <li className="shortcut-row" data-active={shortcut.isEnabled && failure === null}>
      <Switch
        label={he.shortcuts.enabled}
        isChecked={shortcut.isEnabled}
        isDisabled={setEnabled.isPending}
        onChange={(isEnabled) => setEnabled.mutate({ id: shortcut.id, isEnabled })}
      />
      <div className="shortcut-row__details">
        <span className="shortcut-row__label">{shortcut.label}</span>
        <span className="shortcut-row__text" dir="auto" title={description}>
          {description}
        </span>
        {failure !== null && (
          <span className="shortcut-row__error">
            {he.shortcuts.notWorking(errorMessage(failure))}
          </span>
        )}
        {failedMutation !== undefined && (
          <span className="shortcut-row__error" role="alert">
            {errorMessage(failedMutation.error)}
          </span>
        )}
      </div>
      <kbd className="shortcut-row__hotkey" dir="ltr">
        {formatHotkey(shortcut.hotkey)}
      </kbd>
      <div className="shortcut-row__actions">
        {isConfirmingRemoval ? (
          <>
            <span className="shortcut-row__confirm">
              {he.shortcuts.confirmRemove(shortcut.label)}
            </span>
            <Button
              variant="danger"
              disabled={removeShortcut.isPending}
              onClick={() => removeShortcut.mutate(shortcut.id)}
            >
              {he.shortcuts.remove}
            </Button>
            <Button onClick={() => setIsConfirmingRemoval(false)}>{he.editor.cancel}</Button>
          </>
        ) : (
          <>
            <Button onClick={() => onEdit(shortcut)}>{he.shortcuts.edit}</Button>
            <Button variant="danger" onClick={() => setIsConfirmingRemoval(true)}>
              {he.shortcuts.remove}
            </Button>
          </>
        )}
      </div>
    </li>
  );
}
