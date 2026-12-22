import { describe, expect, it } from "vitest";

import { resolveTheme } from "./resolveTheme";

describe("resolveTheme", () => {
  it("follows the system when the theme is system", () => {
    expect(resolveTheme("system", true)).toBe("dark");
    expect(resolveTheme("system", false)).toBe("light");
  });

  it("keeps an explicit choice whatever the system prefers", () => {
    expect(resolveTheme("light", true)).toBe("light");
    expect(resolveTheme("dark", false)).toBe("dark");
  });
});
