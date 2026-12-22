import type { AppliedTheme } from "./resolveTheme";

export function applyTheme(theme: AppliedTheme) {
  document.documentElement.dataset.theme = theme;
}
