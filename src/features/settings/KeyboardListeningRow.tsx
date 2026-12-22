import { he } from "../../i18n/he";
import { useFailureOf, useShortcuts } from "../shortcuts/useShortcuts";
import { listeningShortcuts } from "./listeningShortcuts";
import { SettingRow } from "./SettingRow";

export function KeyboardListeningRow() {
  const shortcuts = useShortcuts();
  const failureOf = useFailureOf();
  const listening = listeningShortcuts(shortcuts.data ?? [], failureOf);

  return (
    <>
      <SettingRow
        label={he.settings.keyboardListening}
        description={he.settings.keyboardListeningHint}
      >
        <span className="settings-page__status" data-active={listening.length > 0}>
          {listening.length > 0
            ? he.settings.listeningOn(listening.length)
            : he.settings.listeningOff}
        </span>
      </SettingRow>
      {listening.length > 0 && (
        <details className="settings-page__listening">
          <summary>{he.settings.listeningShortcuts}</summary>
          <ul>
            {listening.map((shortcut) => (
              <li key={shortcut.id}>{shortcut.label}</li>
            ))}
          </ul>
        </details>
      )}
    </>
  );
}
