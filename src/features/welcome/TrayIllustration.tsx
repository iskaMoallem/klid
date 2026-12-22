import appIconSmall from "../../assets/app-icon-small.svg";
import { he } from "../../i18n/he";

const SAMPLE_TIME = "20:15";

export function TrayIllustration() {
  return (
    <div className="tray" dir="ltr" role="img" aria-label={he.welcome.trayLabel}>
      <span className="tray__chevron">^</span>
      <img className="tray__icon" src={appIconSmall} alt="" />
      <span className="tray__clock">{SAMPLE_TIME}</span>
    </div>
  );
}
