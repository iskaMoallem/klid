import type { AppError, Shortcut } from "../../bindings";
import { HotkeyKeys } from "../../components/HotkeyKeys";
import { Switch } from "../../components/Switch";
import { he } from "../../i18n/he";
import { errorMessage } from "../../lib/errorMessage";
import { describeAction } from "./actions/describeAction";
import { useSetShortcutEnabled } from "./useShortcuts";

type ShortcutRowProps = {
  shortcut: Shortcut;
  failure: AppError | null;
  onEdit: (shortcut: Shortcut) => void;
};

export function ShortcutRow({ shortcut, failure, onEdit }: ShortcutRowProps) {
  const setEnabled = useSetShortcutEnabled();
  const problem =
    failure !== null
      ? he.shortcuts.notWorking(errorMessage(failure))
      : setEnabled.isError
        ? errorMessage(setEnabled.error)
        : null;

  return (
    <li
      className="shortcut-row"
      data-problem={problem !== null}
      data-active={shortcut.isEnabled && failure === null}
    >
      <button
        type="button"
        className="shortcut-row__open"
        aria-label={`${he.shortcuts.edit}: ${shortcut.label}`}
        onClick={() => onEdit(shortcut)}
      >
        <span className="shortcut-row__title">
          <span className="shortcut-row__label">{shortcut.label}</span>
          {shortcut.overridesSystem && (
            <span className="shortcut-row__tag">{he.shortcuts.overridesWindows}</span>
          )}
        </span>
        {problem === null ? (
          <span className="shortcut-row__text" dir="auto">
            {describeAction(shortcut.action)}
          </span>
        ) : (
          <span className="shortcut-row__problem">{problem}</span>
        )}
      </button>
      <HotkeyKeys hotkey={shortcut.hotkey} />
      <Switch
        label={he.shortcuts.enabled}
        isChecked={shortcut.isEnabled}
        isDisabled={setEnabled.isPending}
        onChange={(isEnabled) => setEnabled.mutate({ id: shortcut.id, isEnabled })}
      />
    </li>
  );
}
