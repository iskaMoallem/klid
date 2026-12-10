import { describe, expect, it } from "vitest";

import type { Key } from "../bindings";
import { type KeyPress, readHotkey } from "./readHotkey";

const SUPPORTED_KEYS: readonly Key[] = ["KeyA", "Digit2", "F13"];

function press(code: string, modifiers: Partial<KeyPress> = {}): KeyPress {
  return { code, ctrlKey: false, altKey: false, shiftKey: false, metaKey: false, ...modifiers };
}

describe("readHotkey", () => {
  it("writes modifiers in canonical order before the key", () => {
    expect(readHotkey(press("Digit2", { shiftKey: true, ctrlKey: true }), SUPPORTED_KEYS)).toBe(
      "Ctrl+Shift+Digit2",
    );
  });

  it("maps the meta key to Win", () => {
    expect(readHotkey(press("KeyA", { metaKey: true, altKey: true }), SUPPORTED_KEYS)).toBe(
      "Alt+Win+KeyA",
    );
  });

  it("reads a key without modifiers", () => {
    expect(readHotkey(press("F13"), SUPPORTED_KEYS)).toBe("F13");
  });

  it("ignores a lone modifier press", () => {
    expect(readHotkey(press("ControlLeft", { ctrlKey: true }), SUPPORTED_KEYS)).toBeNull();
  });

  it("ignores keys the app does not support", () => {
    expect(readHotkey(press("Space", { ctrlKey: true }), SUPPORTED_KEYS)).toBeNull();
  });
});
