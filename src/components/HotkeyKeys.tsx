import { he } from "../i18n/he";
import { hotkeyParts } from "../lib/formatHotkey";
import { systemShortcutName } from "../lib/systemShortcuts";
import "./HotkeyKeys.css";

const COPILOT_KEY = "copilotKey";

type HotkeyKeysProps = {
  hotkey: string;
};

function keysOf(hotkey: string): string[] {
  return systemShortcutName(hotkey) === COPILOT_KEY
    ? [he.overrides.names.copilotKey]
    : hotkeyParts(hotkey);
}

export function HotkeyKeys({ hotkey }: HotkeyKeysProps) {
  return (
    <span className="hotkey-keys" dir="ltr">
      {keysOf(hotkey).map((part) => (
        <kbd key={part} className="hotkey-keys__key">
          {part}
        </kbd>
      ))}
    </span>
  );
}
