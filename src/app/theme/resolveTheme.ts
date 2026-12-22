import type { Theme } from "../../bindings";

export type AppliedTheme = "light" | "dark";

export function resolveTheme(theme: Theme, prefersDark: boolean): AppliedTheme {
  if (theme === "system") {
    return prefersDark ? "dark" : "light";
  }
  return theme;
}
