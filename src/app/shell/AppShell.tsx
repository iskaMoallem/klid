import { Route, Routes, useNavigate } from "react-router";

import { useCloseNotice } from "../../features/closeNotice/useCloseNotice";
import { StartupNotice } from "../../features/startup/StartupNotice";
import { useStartupReport } from "../../features/startup/useStartupReport";
import { WelcomeScreen } from "../../features/welcome/WelcomeScreen";
import { usePreferences } from "../../hooks/usePreferences";
import { routes } from "../routes";
import { useAppliedTheme } from "../theme/useAppliedTheme";
import { Sidebar } from "./Sidebar";
import "./AppShell.css";

const SHORTCUTS_PATH = "/";

export function AppShell() {
  useAppliedTheme();
  useCloseNotice();
  const report = useStartupReport();
  const preferences = usePreferences();
  const navigate = useNavigate();

  if (report.isPending || preferences.isPending) {
    return null;
  }
  if (report.data?.showsWelcome === true && preferences.data?.onboardingCompleted === false) {
    return <WelcomeScreen onFinish={() => void navigate(SHORTCUTS_PATH)} />;
  }
  return (
    <div className="app-shell">
      <Sidebar routes={routes} />
      <div className="app-shell__content">
        <StartupNotice />
        <Routes>
          {routes.map(({ path, Page }) => (
            <Route key={path} path={path} element={<Page />} />
          ))}
        </Routes>
      </div>
    </div>
  );
}
