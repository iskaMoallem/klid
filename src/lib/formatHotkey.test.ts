import { describe, expect, it } from "vitest";

import { formatHotkey, formatKey } from "./formatHotkey";

describe("formatKey", () => {
  it("shows letters without the Key prefix", () => {
    expect(formatKey("KeyA")).toBe("A");
  });

  it("shows digits without the Digit prefix", () => {
    expect(formatKey("Digit2")).toBe("2");
  });

  it("keeps function keys as they are", () => {
    expect(formatKey("F13")).toBe("F13");
  });
});

describe("formatHotkey", () => {
  it("joins modifiers and key with spaced plus signs", () => {
    expect(formatHotkey("Ctrl+Shift+Digit2")).toBe("Ctrl + Shift + 2");
  });

  it("formats a key without modifiers", () => {
    expect(formatHotkey("F24")).toBe("F24");
  });

  it("formats every modifier", () => {
    expect(formatHotkey("Ctrl+Alt+Shift+Win+KeyZ")).toBe("Ctrl + Alt + Shift + Win + Z");
  });
});
