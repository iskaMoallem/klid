import { useState } from "react";

import type { Shortcut } from "../../bindings";
import { Button } from "../../components/Button";
import { he } from "../../i18n/he";
import { ShortcutEditor } from "./ShortcutEditor";
import { ShortcutList } from "./ShortcutList";
import { useShortcuts } from "./useShortcuts";
import "./ShortcutsPage.css";

type EditorState = { isOpen: false } | { isOpen: true; shortcut: Shortcut | null };

const CLOSED: EditorState = { isOpen: false };

export function ShortcutsPage() {
  const shortcuts = useShortcuts();
  const [editor, setEditor] = useState<EditorState>(CLOSED);

  return (
    <main className="shortcuts-page">
      <header className="shortcuts-page__header">
        <div>
          <h1 className="shortcuts-page__title">{he.shortcuts.title}</h1>
          <p className="shortcuts-page__subtitle">{he.shortcuts.subtitle}</p>
        </div>
        <Button
          variant="primary"
          disabled={editor.isOpen}
          onClick={() => setEditor({ isOpen: true, shortcut: null })}
        >
          {he.shortcuts.add}
        </Button>
      </header>
      {editor.isOpen && (
        <ShortcutEditor
          key={editor.shortcut?.id ?? "new"}
          shortcut={editor.shortcut}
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
          shortcuts={shortcuts.data}
          onEdit={(shortcut) => setEditor({ isOpen: true, shortcut })}
        />
      )}
    </main>
  );
}
