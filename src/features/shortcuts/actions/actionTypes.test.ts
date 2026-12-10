import { describe, expect, it } from "vitest";

import { he } from "../../../i18n/he";
import { actionProblem, emptyAction, isPasteShortcut, toolTypes } from "./actionTypes";

describe("toolTypes", () => {
  it("lists every action except pasting text", () => {
    expect(toolTypes).toEqual(["fixLayout"]);
  });
});

describe("emptyAction", () => {
  it("starts a layout fix without switching the keyboard", () => {
    expect(emptyAction("fixLayout")).toEqual({ type: "fixLayout", switchLanguage: false });
  });

  it("starts a paste with no text", () => {
    expect(emptyAction("pasteText")).toEqual({ type: "pasteText", text: "" });
  });
});

describe("isPasteShortcut", () => {
  const shortcut = { id: "1", label: "a", hotkey: "Ctrl+KeyA", isEnabled: true };

  it("separates paste shortcuts from tools", () => {
    expect(isPasteShortcut({ ...shortcut, action: { type: "pasteText", text: "a" } })).toBe(true);
    expect(
      isPasteShortcut({ ...shortcut, action: { type: "fixLayout", switchLanguage: true } }),
    ).toBe(false);
  });
});

describe("actionProblem", () => {
  it("requires text to paste", () => {
    expect(actionProblem({ type: "pasteText", text: "" })).toBe(he.editor.missingText);
    expect(actionProblem({ type: "pasteText", text: "a" })).toBeNull();
  });

  it("accepts any layout fix", () => {
    expect(actionProblem({ type: "fixLayout", switchLanguage: false })).toBeNull();
  });
});
