import type { Key, Modifier } from "../bindings";

export type KeyPress = Pick<KeyboardEvent, "code" | "ctrlKey" | "altKey" | "shiftKey" | "metaKey">;

type ModifierFlag = "ctrlKey" | "altKey" | "shiftKey" | "metaKey";

const MODIFIER_FLAGS: readonly (readonly [Modifier, ModifierFlag])[] = [
  ["Ctrl", "ctrlKey"],
  ["Alt", "altKey"],
  ["Shift", "shiftKey"],
  ["Win", "metaKey"],
];

const HOTKEY_SEPARATOR = "+";

export function readHotkey(press: KeyPress, supportedKeys: readonly Key[]): string | null {
  const key = supportedKeys.find((supported) => supported === press.code);
  if (key === undefined) {
    return null;
  }
  const modifiers = MODIFIER_FLAGS.filter(([, flag]) => press[flag]).map(([modifier]) => modifier);
  return [...modifiers, key].join(HOTKEY_SEPARATOR);
}
