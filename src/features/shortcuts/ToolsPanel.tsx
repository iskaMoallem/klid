import type { AppError, Shortcut } from "../../bindings";
import { Switch } from "../../components/Switch";
import { he } from "../../i18n/he";
import { errorMessage } from "../../lib/errorMessage";
import { formatHotkey } from "../../lib/formatHotkey";
import { type ToolType, toolTypes } from "./actions/actionTypes";
import { useSetShortcutEnabled } from "./useShortcuts";
import "./ToolsPanel.css";

type ToolsPanelProps = {
  shortcuts: Shortcut[];
  failureOf: (shortcut: Shortcut) => AppError | null;
  onOpen: (tool: ToolType, shortcut: Shortcut | null) => void;
};

type ToolItemProps = {
  tool: ToolType;
  shortcut: Shortcut | null;
  failure: AppError | null;
  onOpen: () => void;
};

function ToolItem({ tool, shortcut, failure, onOpen }: ToolItemProps) {
  const setEnabled = useSetShortcutEnabled();
  const name = he.actions.types[tool];
  return (
    <li className="tool-item" data-active={(shortcut?.isEnabled ?? false) && failure === null}>
      <button type="button" className="tool-item__open" onClick={onOpen}>
        <span className="tool-item__name">{name}</span>
        {shortcut === null ? (
          <span className="tool-item__hotkey tool-item__hotkey--empty">{he.tools.notSet}</span>
        ) : (
          <kbd className="tool-item__hotkey" dir="ltr">
            {formatHotkey(shortcut.hotkey)}
          </kbd>
        )}
      </button>
      {shortcut !== null && (
        <Switch
          label={he.shortcuts.enabled}
          isChecked={shortcut.isEnabled}
          isDisabled={setEnabled.isPending}
          onChange={(isEnabled) => setEnabled.mutate({ id: shortcut.id, isEnabled })}
        />
      )}
      {failure !== null && (
        <span className="tool-item__error">{he.shortcuts.notWorking(errorMessage(failure))}</span>
      )}
      {setEnabled.isError && (
        <span className="tool-item__error" role="alert">
          {errorMessage(setEnabled.error)}
        </span>
      )}
    </li>
  );
}

export function ToolsPanel({ shortcuts, failureOf, onOpen }: ToolsPanelProps) {
  return (
    <aside className="tools-panel">
      <h2 className="tools-panel__title">{he.tools.title}</h2>
      <ul className="tools-panel__list">
        {toolTypes.map((tool) => {
          const shortcut = shortcuts.find((candidate) => candidate.action.type === tool) ?? null;
          return (
            <ToolItem
              key={tool}
              tool={tool}
              shortcut={shortcut}
              failure={shortcut === null ? null : failureOf(shortcut)}
              onOpen={() => onOpen(tool, shortcut)}
            />
          );
        })}
      </ul>
    </aside>
  );
}
