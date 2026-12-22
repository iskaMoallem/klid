import { describe, expect, it } from "vitest";

import { he } from "../../i18n/he";
import { startupMessage } from "./startupMessage";

describe("startupMessage", () => {
  it("is empty after a normal start", () => {
    expect(startupMessage({ corruptSettingsBackup: null, newerSettingsVersion: null })).toBeNull();
  });

  it("tells where a corrupt file was kept", () => {
    expect(
      startupMessage({ corruptSettingsBackup: "C:\\backup.json", newerSettingsVersion: null }),
    ).toBe(he.startup.corruptSettings("C:\\backup.json"));
  });

  it("warns that settings from a newer version are read only", () => {
    expect(startupMessage({ corruptSettingsBackup: null, newerSettingsVersion: 3 })).toBe(
      he.startup.newerSettings,
    );
  });
});
