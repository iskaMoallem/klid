import { useState } from "react";

import { Button } from "../../components/Button";
import { he } from "../../i18n/he";
import { useStartupReport } from "./useStartupReport";
import "./StartupNotice.css";

export function StartupNotice() {
  const report = useStartupReport();
  const [isDismissed, setIsDismissed] = useState(false);
  const backup = report.data?.corruptSettingsBackup ?? null;
  if (backup === null || isDismissed) {
    return null;
  }
  return (
    <section className="startup-notice" role="alert">
      <p className="startup-notice__message">{he.startup.corruptSettings(backup)}</p>
      <Button onClick={() => setIsDismissed(true)}>{he.startup.dismiss}</Button>
    </section>
  );
}
