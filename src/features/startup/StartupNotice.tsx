import { useState } from "react";

import { Button } from "../../components/Button";
import { he } from "../../i18n/he";
import { startupMessage } from "./startupMessage";
import { useStartupReport } from "./useStartupReport";
import "./StartupNotice.css";

export function StartupNotice() {
  const report = useStartupReport();
  const [isDismissed, setIsDismissed] = useState(false);
  const message = report.data ? startupMessage(report.data) : null;
  if (message === null || isDismissed) {
    return null;
  }
  return (
    <section className="startup-notice" role="alert">
      <p className="startup-notice__message">{message}</p>
      <Button onClick={() => setIsDismissed(true)}>{he.startup.dismiss}</Button>
    </section>
  );
}
