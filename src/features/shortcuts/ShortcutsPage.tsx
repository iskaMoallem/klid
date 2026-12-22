import { useState } from "react";

import type { Shortcut } from "../../bindings";
import { Button } from "../../components/Button";
import { Page } from "../../components/Page";
import { QueryStatus } from "../../components/QueryStatus";
import { he } from "../../i18n/he";
import { isListedShortcut } from "./actions/actionTypes";
import { ShortcutEditor } from "./ShortcutEditor";
import { ShortcutList } from "./ShortcutList";
import { useFailureOf, useShortcuts } from "./useShortcuts";

type Editing = { shortcut: Shortcut | null };

export function ShortcutsPage() {
  const shortcuts = useShortcuts();
  const failureOf = useFailureOf();
  const [editing, setEditing] = useState<Editing | null>(null);

  const addButton = (
    <Button
      variant="primary"
      disabled={editing !== null}
      onClick={() => setEditing({ shortcut: null })}
    >
      {he.shortcuts.add}
    </Button>
  );

  return (
    <Page title={he.nav.shortcuts} actions={addButton}>
      {editing !== null && (
        <ShortcutEditor
          key={editing.shortcut?.id ?? "new"}
          shortcut={editing.shortcut}
          actionType="pasteText"
          onClose={() => setEditing(null)}
        />
      )}
      <QueryStatus isPending={shortcuts.isPending} isError={shortcuts.isError} />
      {shortcuts.isSuccess && (
        <ShortcutList
          shortcuts={shortcuts.data.filter(isListedShortcut)}
          failureOf={failureOf}
          onEdit={(shortcut) => setEditing({ shortcut })}
        />
      )}
    </Page>
  );
}
