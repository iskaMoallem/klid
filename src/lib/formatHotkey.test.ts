import { describe, expect, it } from "vitest";

import { formatKey, hotkeyParts } from "./formatHotkey";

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

describe("hotkeyParts", () => {
  it("splits modifiers and the formatted key", () => {
    expect(hotkeyParts("Ctrl+Shift+Digit2")).toEqual(["Ctrl", "Shift", "2"]);
  });

  it("keeps a key without modifiers on its own", () => {
    expect(hotkeyParts("F24")).toEqual(["F24"]);
  });

  it("keeps every modifier in order", () => {
    expect(hotkeyParts("Ctrl+Alt+Shift+Win+KeyZ")).toEqual(["Ctrl", "Alt", "Shift", "Win", "Z"]);
  });
});
