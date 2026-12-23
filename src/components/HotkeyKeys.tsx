import { hotkeyParts } from "../lib/formatHotkey";
import "./HotkeyKeys.css";

type HotkeyKeysProps = {
  hotkey: string;
};

export function HotkeyKeys({ hotkey }: HotkeyKeysProps) {
  return (
    <span className="hotkey-keys" dir="ltr">
      {hotkeyParts(hotkey).map((part) => (
        <kbd key={part} className="hotkey-keys__key">
          {part}
        </kbd>
      ))}
    </span>
  );
}
