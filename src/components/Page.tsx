import type { ReactNode } from "react";

import "./Page.css";

type PageProps = {
  title: string;
  note?: string;
  actions?: ReactNode;
  children?: ReactNode;
};

export function Page({ title, note, actions, children }: PageProps) {
  return (
    <main className="page">
      <header className="page__header">
        <h1 className="page__title">{title}</h1>
        {actions}
      </header>
      {note !== undefined && <p className="page__note">{note}</p>}
      {children}
    </main>
  );
}
