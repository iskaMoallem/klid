import { useState } from "react";

import appIcon from "../../assets/app-icon.svg";
import type { AppError, Shortcut } from "../../bindings";
import { Button } from "../../components/Button";
import { he } from "../../i18n/he";
import { StartupNotice } from "../startup/StartupNotice";
import { type ActionType, isListedShortcut } from "./actions/actionTypes";
import { ShortcutEditor } from "./ShortcutEditor";
import { ShortcutList } from "./ShortcutList";
import { ToolsPanel } from "./ToolsPanel";
import { useRegistrationFailures, useShortcuts } from "./useShortcuts";
import "./ShortcutsPage.css";

type EditorState =
  { isOpen: false } | { isOpen: true; shortcut: Shortcut | null; actionType: ActionType };

const CLOSED: EditorState = { isOpen: false };

export function ShortcutsPage() {
  const shortcuts = useShortcuts();
  const failures = useRegistrationFailures();
  const [editor, setEditor] = useState<EditorState>(CLOSED);

  function failureOf(shortcut: Shortcut): AppError | null {
    return failures.data?.find((failure) => failure.shortcutId === shortcut.id)?.error ?? null;
  }

  function open(actionType: ActionType, shortcut: Shortcut | null) {
    setEditor({ isOpen: true, shortcut, actionType });
  }

  return (
    <main className="shortcuts-page">
      <header className="shortcuts-page__header">
        <div className="shortcuts-page__heading">
          <img className="shortcuts-page__icon" src={appIcon} alt={he.app.name} />
          <div>
            <h1 className="shortcuts-page__title">{he.shortcuts.title}</h1>
            <p className="shortcuts-page__subtitle">{he.shortcuts.subtitle}</p>
          </div>
        </div>
        <Button variant="primary" disabled={editor.isOpen} onClick={() => open("pasteText", null)}>
          {he.shortcuts.add}
        </Button>
      </header>
      <StartupNotice />
      <div className="shortcuts-page__body">
        <div className="shortcuts-page__main">
          {editor.isOpen && (
            <ShortcutEditor
              key={editor.shortcut?.id ?? `new-${editor.actionType}`}
              shortcut={editor.shortcut}
              actionType={editor.actionType}
              onClose={() => setEditor(CLOSED)}
            />
          )}
          {shortcuts.isPending && <p className="shortcuts-page__status">{he.shortcuts.loading}</p>}
          {shortcuts.isError && (
            <p className="shortcuts-page__status" role="alert">
              {he.shortcuts.loadFailed}
            </p>
          )}
          {shortcuts.isSuccess && (
            <ShortcutList
              shortcuts={shortcuts.data.filter(isListedShortcut)}
              failureOf={failureOf}
              onEdit={(shortcut) => open("pasteText", shortcut)}
            />
          )}
        </div>
        {shortcuts.isSuccess && (
          <ToolsPanel shortcuts={shortcuts.data} failureOf={failureOf} onOpen={open} />
        )}
      </div>
    </main>
  );
}
