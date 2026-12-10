import { useEffect } from "react";

import { commands } from "../bindings";

function ignoreFailure() {
  return undefined;
}

export function useHotkeysPaused(isPaused: boolean) {
  useEffect(() => {
    if (!isPaused) {
      return;
    }
    commands.pauseHotkeys().catch(ignoreFailure);
    return () => {
      commands.resumeHotkeys().catch(ignoreFailure);
    };
  }, [isPaused]);
}
