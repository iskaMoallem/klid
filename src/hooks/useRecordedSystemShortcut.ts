import { useEffect, useRef } from "react";

import { events } from "../bindings";

function ignoreFailure() {
  return undefined;
}

export function useRecordedSystemShortcut(
  isRecording: boolean,
  onRecorded: (hotkey: string) => void,
) {
  const onRecordedRef = useRef(onRecorded);

  useEffect(() => {
    onRecordedRef.current = onRecorded;
  }, [onRecorded]);

  useEffect(() => {
    if (!isRecording) {
      return;
    }
    let isListening = true;
    const unlisten = events.systemShortcutRecorded.listen((event) => {
      if (isListening) {
        onRecordedRef.current(event.payload.hotkey);
      }
    });
    return () => {
      isListening = false;
      unlisten.then((stop) => stop(), ignoreFailure);
    };
  }, [isRecording]);
}
