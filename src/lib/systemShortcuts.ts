import { SYSTEM_SHORTCUTS, type SystemShortcutName } from "../bindings";

export function systemShortcutName(hotkey: string): SystemShortcutName | null {
  return SYSTEM_SHORTCUTS.find((known) => known.hotkey === hotkey)?.name ?? null;
}
