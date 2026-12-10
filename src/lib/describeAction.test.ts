import { describe, expect, it } from "vitest";

import { he } from "../i18n/he";
import { describeAction, pastedText } from "./describeAction";

describe("describeAction", () => {
  it("describes a paste by its text", () => {
    expect(describeAction({ type: "pasteText", text: "שלום" })).toBe("שלום");
  });

  it("describes a layout fix by name", () => {
    expect(describeAction({ type: "fixLayout" })).toBe(he.actions.fixLayout);
  });
});

describe("pastedText", () => {
  it("returns the text of a paste action", () => {
    expect(pastedText({ type: "pasteText", text: "a" })).toBe("a");
  });

  it("returns an empty string for other actions or none", () => {
    expect(pastedText({ type: "fixLayout" })).toBe("");
    expect(pastedText(undefined)).toBe("");
  });
});
