import { Route, Routes } from "react-router";

import { StartupNotice } from "../../features/startup/StartupNotice";
import { routes } from "../routes";
import { useAppliedTheme } from "../theme/useAppliedTheme";
import { Sidebar } from "./Sidebar";
import "./AppShell.css";

export function AppShell() {
  useAppliedTheme();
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
