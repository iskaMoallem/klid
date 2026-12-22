import type { StartupReport } from "../../bindings";
import { he } from "../../i18n/he";

export function startupMessage(report: StartupReport): string | null {
  if (report.corruptSettingsBackup) {
    return he.startup.corruptSettings(report.corruptSettingsBackup);
  }
  if (report.newerSettingsVersion !== null && report.newerSettingsVersion !== undefined) {
    return he.startup.newerSettings;
  }
  return null;
}
