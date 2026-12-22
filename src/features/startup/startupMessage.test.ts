import { describe, expect, it } from "vitest";

import { he } from "../../i18n/he";
import { startupMessage } from "./startupMessage";

describe("startupMessage", () => {
  it("is empty after a normal start", () => {
    expect(
      startupMessage({
        corruptSettingsBackup: null,
        newerSettingsVersion: null,
        showsWelcome: false,
      }),
    ).toBeNull();
  });

  it("tells where a corrupt file was kept", () => {
    expect(
      startupMessage({
        corruptSettingsBackup: "C:\\backup.json",
        newerSettingsVersion: null,
        showsWelcome: false,
      }),
    ).toBe(he.startup.corruptSettings("C:\\backup.json"));
  });

  it("warns that settings from a newer version are read only", () => {
    expect(
      startupMessage({ corruptSettingsBackup: null, newerSettingsVersion: 3, showsWelcome: false }),
    ).toBe(he.startup.newerSettings);
  });
});
