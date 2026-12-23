import { describe, expect, it } from "vitest";

import { systemShortcutName } from "./systemShortcuts";

describe("systemShortcutName", () => {
  it("names a known Windows shortcut", () => {
    expect(systemShortcutName("Win+KeyV")).toBe("clipboardHistory");
  });

  it("recognises a shortcut with Shift as recorded", () => {
    expect(systemShortcutName("Shift+Win+KeyS")).toBe("screenSnip");
  });

  it("is empty for any other hotkey", () => {
    expect(systemShortcutName("Ctrl+Alt+KeyV")).toBeNull();
  });
});
