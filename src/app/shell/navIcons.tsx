import { NavIcon } from "./NavIcon";

export function ShortcutsIcon() {
  return (
    <NavIcon>
      <rect x="1.5" y="3.5" width="13" height="9" rx="2" />
      <path d="M4 6.5h1M7.5 6.5h1M11 6.5h1M5 9.5h6" />
    </NavIcon>
  );
}

export function ToolsIcon() {
  return (
    <NavIcon>
      <path d="M3 4h6M3 8h10M3 12h4" />
      <circle cx="11" cy="4" r="1.6" />
      <circle cx="9" cy="12" r="1.6" />
    </NavIcon>
  );
}

export function SettingsIcon() {
  return (
    <NavIcon>
      <circle cx="8" cy="8" r="2.3" />
      <path d="M8 1.5v2M8 12.5v2M1.5 8h2M12.5 8h2M3.4 3.4l1.4 1.4M11.2 11.2l1.4 1.4M3.4 12.6l1.4-1.4M11.2 4.8l1.4-1.4" />
    </NavIcon>
  );
}

export function AboutIcon() {
  return (
    <NavIcon>
      <circle cx="8" cy="8" r="6.3" />
      <path d="M8 7.2v4M8 4.8v.1" />
    </NavIcon>
  );
}
