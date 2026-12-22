import { openUrl } from "@tauri-apps/plugin-opener";
import type { MouseEvent, ReactNode } from "react";

import "./ExternalLink.css";

type ExternalLinkProps = {
  href: string;
  onError: (error: unknown) => void;
  children: ReactNode;
};

export function ExternalLink({ href, onError, children }: ExternalLinkProps) {
  function handleClick(event: MouseEvent<HTMLAnchorElement>) {
    event.preventDefault();
    openUrl(href).catch(onError);
  }

  return (
    <a className="external-link" href={href} onClick={handleClick}>
      {children}
    </a>
  );
}
