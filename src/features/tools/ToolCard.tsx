import type { AppError, Shortcut } from "../../bindings";
import { Button } from "../../components/Button";
import { HotkeyKeys } from "../../components/HotkeyKeys";
import { Switch } from "../../components/Switch";
import { he } from "../../i18n/he";
import { errorMessage } from "../../lib/errorMessage";
import type { ToolType } from "../shortcuts/actions/actionTypes";
import { useSetShortcutEnabled } from "../shortcuts/useShortcuts";
import "./ToolCard.css";

type ToolCardProps = {
  tool: ToolType;
  shortcut: Shortcut | null;
  failure: AppError | null;
  onEdit: () => void;
};

export function ToolCard({ tool, shortcut, failure, onEdit }: ToolCardProps) {
  const setEnabled = useSetShortcutEnabled();
  const name = he.actions.types[tool];
  const card = he.tools.cards[tool];
  const problem =
    failure !== null
      ? he.shortcuts.notWorking(errorMessage(failure))
      : setEnabled.isError
        ? errorMessage(setEnabled.error)
        : null;

  return (
    <li className="tool-card" data-problem={problem !== null}>
      <span className="tool-card__badge" dir="ltr" aria-hidden="true">
        {card.badge}
      </span>
      <div className="tool-card__details">
        <span className="tool-card__name">{name}</span>
        <span className="tool-card__description">{card.description}</span>
        {problem !== null && <span className="tool-card__problem">{problem}</span>}
      </div>
      {shortcut === null ? (
        <span className="tool-card__unset">{he.tools.notSet}</span>
      ) : (
        <>
          <HotkeyKeys hotkey={shortcut.hotkey} />
          <Switch
            label={he.shortcuts.enabled}
            isChecked={shortcut.isEnabled}
            isDisabled={setEnabled.isPending}
            onChange={(isEnabled) => setEnabled.mutate({ id: shortcut.id, isEnabled })}
          />
        </>
      )}
      <Button aria-label={`${he.tools.edit}: ${name}`} onClick={onEdit}>
        {he.tools.edit}
      </Button>
    </li>
  );
}
