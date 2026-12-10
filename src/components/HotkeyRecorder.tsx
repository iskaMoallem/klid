import { type KeyboardEvent, useState } from "react";

import { useHotkeysPaused } from "../hooks/useHotkeysPaused";
import { useSupportedKeys } from "../hooks/useSupportedKeys";
import { he } from "../i18n/he";
import { formatHotkey } from "../lib/formatHotkey";
import { readHotkey } from "../lib/readHotkey";
import "./HotkeyRecorder.css";

const CANCEL_KEY = "Escape";

type HotkeyRecorderProps = {
  label: string;
  hotkey: string | null;
  onChange: (hotkey: string) => void;
};

export function HotkeyRecorder({ label, hotkey, onChange }: HotkeyRecorderProps) {
  const [isRecording, setIsRecording] = useState(false);
  const supportedKeys = useSupportedKeys().data ?? [];
  const { hasResumeFailed } = useHotkeysPaused(isRecording);

  function handleKeyDown(event: KeyboardEvent<HTMLButtonElement>) {
    if (!isRecording) {
      return;
    }
    event.preventDefault();
    if (event.code === CANCEL_KEY) {
      setIsRecording(false);
      return;
    }
    const recorded = readHotkey(event, supportedKeys);
    if (recorded !== null) {
      onChange(recorded);
      setIsRecording(false);
    }
  }

  return (
    <div className="hotkey-recorder">
      <span className="hotkey-recorder__label">{label}</span>
      <button
        type="button"
        className="hotkey-recorder__field"
        data-recording={isRecording}
        onClick={() => setIsRecording(true)}
        onKeyDown={handleKeyDown}
        onBlur={() => setIsRecording(false)}
      >
        {isRecording ? (
          <span className="hotkey-recorder__prompt">{he.recorder.listening}</span>
        ) : hotkey === null ? (
          <span className="hotkey-recorder__prompt">{he.recorder.empty}</span>
        ) : (
          <kbd className="hotkey-recorder__value" dir="ltr">
            {formatHotkey(hotkey)}
          </kbd>
        )}
        <span className="hotkey-recorder__action">
          {hotkey === null ? he.recorder.record : he.recorder.rerecord}
        </span>
      </button>
      {hasResumeFailed ? (
        <span className="hotkey-recorder__error" role="alert">
          {he.recorder.resumeFailed}
        </span>
      ) : (
        <span className="hotkey-recorder__hint">{he.recorder.hint}</span>
      )}
    </div>
  );
}
