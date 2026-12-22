import { describe, expect, it } from "vitest";

import { shouldNotify } from "./shouldNotify";

describe("shouldNotify", () => {
  it("notifies the first time the window closes", () => {
    expect(shouldNotify(true, false)).toBe(true);
  });

  it("notifies only once per launch", () => {
    expect(shouldNotify(true, true)).toBe(false);
  });

  it("stays quiet when the notice is turned off", () => {
    expect(shouldNotify(false, false)).toBe(false);
  });
});
