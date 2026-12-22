import type { ComponentType } from "react";

import { AboutPage } from "../features/about/AboutPage";
import { SettingsPage } from "../features/settings/SettingsPage";
import { ShortcutsPage } from "../features/shortcuts/ShortcutsPage";
import { ToolsPage } from "../features/tools/ToolsPage";
import { he } from "../i18n/he";
import { AboutIcon, SettingsIcon, ShortcutsIcon, ToolsIcon } from "./shell/navIcons";

export type AppRoute = {
  path: string;
  label: string;
  Icon: ComponentType;
  Page: ComponentType;
};

export const routes: readonly AppRoute[] = [
  { path: "/", label: he.nav.shortcuts, Icon: ShortcutsIcon, Page: ShortcutsPage },
  { path: "/tools", label: he.nav.tools, Icon: ToolsIcon, Page: ToolsPage },
  { path: "/settings", label: he.nav.settings, Icon: SettingsIcon, Page: SettingsPage },
  { path: "/about", label: he.nav.about, Icon: AboutIcon, Page: AboutPage },
];
