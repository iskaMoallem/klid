import type { AppError, Shortcut } from "../../bindings";
import { isSupported } from "../shortcuts/actions/actionTypes";

export function listeningShortcuts(
  shortcuts: readonly Shortcut[],
  failureOf: (shortcut: Shortcut) => AppError | null,
): Shortcut[] {
  return shortcuts.filter(
    (shortcut) =>
      shortcut.isEnabled &&
      shortcut.overridesSystem &&
      isSupported(shortcut.action) &&
      failureOf(shortcut) === null,
  );
}
