import { useState } from "react";

import type { Shortcut } from "../../bindings";
import { Page } from "../../components/Page";
import { QueryStatus } from "../../components/QueryStatus";
import { he } from "../../i18n/he";
import { type ToolType, toolTypes } from "../shortcuts/actions/actionTypes";
import { EditorDialog } from "../shortcuts/editor/EditorDialog";
import { useFailureOf, useShortcuts } from "../shortcuts/useShortcuts";
import { ToolCard } from "./ToolCard";
import "./ToolsPage.css";

type Editing = { tool: ToolType; shortcut: Shortcut | null };

function shortcutFor(shortcuts: Shortcut[], tool: ToolType): Shortcut | null {
  return shortcuts.find((shortcut) => shortcut.action.type === tool) ?? null;
}

export function ToolsPage() {
  const shortcuts = useShortcuts();
  const failureOf = useFailureOf();
  const [editing, setEditing] = useState<Editing | null>(null);

  return (
    <Page title={he.nav.tools} note={he.tools.note}>
      <QueryStatus isPending={shortcuts.isPending} isError={shortcuts.isError} />
      {shortcuts.isSuccess && (
        <ul className="tools-page__list">
          {toolTypes.map((tool) => {
            const shortcut = shortcutFor(shortcuts.data, tool);
            return (
              <ToolCard
                key={tool}
                tool={tool}
                shortcut={shortcut}
                failure={shortcut === null ? null : failureOf(shortcut)}
                onEdit={() => setEditing({ tool, shortcut })}
              />
            );
          })}
        </ul>
      )}
      {editing !== null && (
        <EditorDialog
          key={editing.tool}
          shortcut={editing.shortcut}
          actionType={editing.tool}
          onClose={() => setEditing(null)}
        />
      )}
    </Page>
  );
}
