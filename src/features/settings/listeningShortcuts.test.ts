import { describe, expect, it } from "vitest";

import type { AppError, Shortcut } from "../../bindings";
import { listeningShortcuts } from "./listeningShortcuts";

function shortcut(id: string, changes: Partial<Shortcut> = {}): Shortcut {
  return {
    id,
    label: id,
    hotkey: "Win+KeyV",
    action: { type: "pasteText", text: "a" },
    isEnabled: true,
    overridesSystem: true,
    ...changes,
  };
}

const noFailure = () => null;

describe("listeningShortcuts", () => {
  it("lists the enabled shortcuts that override Windows", () => {
    const overriding = shortcut("overriding");
    const normal = shortcut("normal", { overridesSystem: false });

    expect(listeningShortcuts([overriding, normal], noFailure)).toEqual([overriding]);
  });

  it("leaves out a disabled override", () => {
    expect(listeningShortcuts([shortcut("off", { isEnabled: false })], noFailure)).toEqual([]);
  });

  it("leaves out an override that is not working", () => {
    const failure: AppError = { kind: "Platform", detail: "hook" };
    expect(listeningShortcuts([shortcut("failed")], () => failure)).toEqual([]);
  });

  it("leaves out an override whose action is not supported", () => {
    const unsupported = shortcut("future", { action: { type: "unsupported", original: "{}" } });
    expect(listeningShortcuts([unsupported], noFailure)).toEqual([]);
  });
});
