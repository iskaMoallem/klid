import { describe, expect, it } from "vitest";

import { he } from "../../../i18n/he";
import { actionProblem, emptyAction, isListedShortcut, toolTypes } from "./actionTypes";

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

describe("isListedShortcut", () => {
  const shortcut = {
    id: "1",
    label: "a",
    hotkey: "Ctrl+KeyA",
    isEnabled: true,
    overridesSystem: false,
  };

  it("separates paste shortcuts from tools", () => {
    expect(isListedShortcut({ ...shortcut, action: { type: "pasteText", text: "a" } })).toBe(true);
    expect(
      isListedShortcut({ ...shortcut, action: { type: "fixLayout", switchLanguage: true } }),
    ).toBe(false);
  });

  it("keeps unsupported shortcuts in the list so they can be edited or removed", () => {
    expect(isListedShortcut({ ...shortcut, action: { type: "unsupported", original: "{}" } })).toBe(
      true,
    );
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
