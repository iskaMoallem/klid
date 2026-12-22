import { describe, expect, it } from "vitest";

import { systemShortcutName } from "./systemShortcuts";

describe("systemShortcutName", () => {
  it("names a known Windows shortcut", () => {
    expect(systemShortcutName("Win+KeyV")).toBe("clipboardHistory");
  });

  it("recognises the Copilot key as recorded", () => {
    expect(systemShortcutName("Shift+Win+F23")).toBe("copilotKey");
  });

  it("is empty for any other hotkey", () => {
    expect(systemShortcutName("Ctrl+Alt+KeyV")).toBeNull();
  });
});
