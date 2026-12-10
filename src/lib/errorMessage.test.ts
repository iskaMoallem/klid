import { describe, expect, it } from "vitest";

import { he } from "../i18n/he";
import { errorMessage, isAppError } from "./errorMessage";

describe("errorMessage", () => {
  it("maps an app error to its Hebrew message by kind", () => {
    expect(errorMessage({ kind: "HotkeyTaken", detail: "Ctrl+Shift+Digit2" })).toBe(
      he.errors.HotkeyTaken,
    );
  });

  it("falls back to the unknown message for anything else", () => {
    expect(errorMessage(new Error("boom"))).toBe(he.errors.unknown);
    expect(errorMessage({ kind: "Other" })).toBe(he.errors.unknown);
    expect(errorMessage(null)).toBe(he.errors.unknown);
  });
});

describe("isAppError", () => {
  it("accepts every app error shape", () => {
    expect(isAppError({ kind: "Storage", detail: "disk full" })).toBe(true);
  });

  it("rejects strings, which Tauri uses for framework failures", () => {
    expect(isAppError("command not found")).toBe(false);
  });
});
