import type { AppError, Shortcut } from "../../bindings";
import { he } from "../../i18n/he";
import { ShortcutRow } from "./ShortcutRow";
import "./ShortcutList.css";

type ShortcutListProps = {
  shortcuts: Shortcut[];
  failureOf: (shortcut: Shortcut) => AppError | null;
  onEdit: (shortcut: Shortcut) => void;
};

export function ShortcutList({ shortcuts, failureOf, onEdit }: ShortcutListProps) {
  if (shortcuts.length === 0) {
    return <p className="shortcut-list__empty">{he.shortcuts.empty}</p>;
  }
  return (
    <ul className="shortcut-list">
      {shortcuts.map((shortcut) => (
        <ShortcutRow
          key={shortcut.id}
          shortcut={shortcut}
          failure={failureOf(shortcut)}
          onEdit={onEdit}
        />
      ))}
    </ul>
  );
}
