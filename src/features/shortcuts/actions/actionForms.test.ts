import { describe, expect, it } from "vitest";

import { actionForms } from "./actionForms";
import { actionTypes } from "./actionTypes";

describe("actionForms", () => {
  it("has a form for every action type", () => {
    expect(Object.keys(actionForms).sort()).toEqual([...actionTypes].sort());
  });
});
