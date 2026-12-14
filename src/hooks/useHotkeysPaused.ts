import { useEffect, useState } from "react";

import { commands } from "../bindings";

function ignoreFailure() {
  return undefined;
}

export function useHotkeysPaused(isPaused: boolean): { hasResumeFailed: boolean } {
  const [hasResumeFailed, setHasResumeFailed] = useState(false);

  useEffect(() => {
    if (!isPaused) {
      return;
    }
    commands.pauseHotkeys().catch(ignoreFailure);
    return () => {
      commands.resumeHotkeys().then(
        (failures) => setHasResumeFailed(failures.length > 0),
        () => setHasResumeFailed(true),
      );
    };
  }, [isPaused]);

  return { hasResumeFailed };
}
