import { describe, expect, it } from "vitest";

import { he } from "../../../i18n/he";
import { describeAction } from "./describeAction";

describe("describeAction", () => {
  it("describes a paste by its text", () => {
    expect(describeAction({ type: "pasteText", text: "שלום" })).toBe(he.actions.pastes("שלום"));
  });

  it("describes a layout fix by name", () => {
    expect(describeAction({ type: "fixLayout", switchLanguage: true })).toBe(he.actions.fixLayout);
  });

  it("says when an action comes from a newer version", () => {
    expect(describeAction({ type: "unsupported", original: "{}" })).toBe(he.actions.unsupported);
  });
});
