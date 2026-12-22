import { NavLink } from "react-router";

import appIconSmall from "../../assets/app-icon-small.svg";
import { he } from "../../i18n/he";
import type { AppRoute } from "../routes";
import "./Sidebar.css";

type SidebarProps = {
  routes: readonly AppRoute[];
};

export function Sidebar({ routes }: SidebarProps) {
  return (
    <nav className="sidebar" aria-label={he.nav.label}>
      <div className="sidebar__brand">
        <img className="sidebar__icon" src={appIconSmall} alt="" />
        <span className="sidebar__wordmark" role="img" aria-label={he.app.name} />
      </div>
      {routes.map(({ path, label, Icon }) => (
        <NavLink key={path} to={path} end className="sidebar__link">
          <Icon />
          {label}
        </NavLink>
      ))}
    </nav>
  );
}
