import { useState } from "react";

import type { Shortcut } from "../../bindings";
import { Page } from "../../components/Page";
import { QueryStatus } from "../../components/QueryStatus";
import { he } from "../../i18n/he";
import type { ToolType } from "../shortcuts/actions/actionTypes";
import { ShortcutEditor } from "../shortcuts/ShortcutEditor";
import { useFailureOf, useShortcuts } from "../shortcuts/useShortcuts";
import { ToolsPanel } from "./ToolsPanel";

type Editing = { tool: ToolType; shortcut: Shortcut | null };

export function ToolsPage() {
  const shortcuts = useShortcuts();
  const failureOf = useFailureOf();
  const [editing, setEditing] = useState<Editing | null>(null);

  return (
    <Page title={he.nav.tools} note={he.tools.note}>
      {editing !== null && (
        <ShortcutEditor
          key={editing.tool}
          shortcut={editing.shortcut}
          actionType={editing.tool}
          onClose={() => setEditing(null)}
        />
      )}
      <QueryStatus isPending={shortcuts.isPending} isError={shortcuts.isError} />
      {shortcuts.isSuccess && (
        <ToolsPanel
          shortcuts={shortcuts.data}
          failureOf={failureOf}
          onOpen={(tool, shortcut) => setEditing({ tool, shortcut })}
        />
      )}
    </Page>
  );
}
