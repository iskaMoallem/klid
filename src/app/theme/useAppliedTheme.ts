import { useEffect, useSyncExternalStore } from "react";

import { usePreferences } from "../../hooks/usePreferences";
import { applyTheme } from "./applyTheme";
import { resolveTheme } from "./resolveTheme";
import { systemPrefersDark, watchSystemTheme } from "./systemTheme";

export function useAppliedTheme() {
  const preferences = usePreferences();
  const prefersDark = useSyncExternalStore(watchSystemTheme, systemPrefersDark);
  const theme = resolveTheme(preferences.data?.theme ?? "system", prefersDark);

  useEffect(() => {
    applyTheme(theme);
  }, [theme]);
}
