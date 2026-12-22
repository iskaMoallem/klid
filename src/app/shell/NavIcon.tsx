import type { ReactNode } from "react";

type NavIconProps = {
  children: ReactNode;
};

export function NavIcon({ children }: NavIconProps) {
  return (
    <svg
      className="nav-icon"
      viewBox="0 0 16 16"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.4"
      aria-hidden="true"
    >
      {children}
    </svg>
  );
}
