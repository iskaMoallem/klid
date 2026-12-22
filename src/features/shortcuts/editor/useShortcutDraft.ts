import { useState } from "react";

import type { Shortcut, ShortcutDraft } from "../../../bindings";
import { he } from "../../../i18n/he";
import {
  type ActionType,
  type SupportedAction,
  actionProblem,
  emptyAction,
  isSupported,
} from "../actions/actionTypes";

function initialAction(shortcut: Shortcut | null, actionType: ActionType): SupportedAction {
  return shortcut !== null && isSupported(shortcut.action)
    ? shortcut.action
    : emptyAction(actionType);
}

function initialLabel(shortcut: Shortcut | null, actionType: ActionType): string {
  if (shortcut !== null) {
    return shortcut.label;
  }
  return actionType === "pasteText" ? "" : he.actions.types[actionType];
}

function missingFieldMessage(
  label: string,
  hotkey: string | null,
  action: SupportedAction,
): string | null {
  if (label.trim() === "") {
    return he.editor.missingLabel;
  }
  if (hotkey === null) {
    return he.editor.missingHotkey;
  }
  return actionProblem(action);
}

export function useShortcutDraft(shortcut: Shortcut | null, actionType: ActionType) {
  const [label, setLabel] = useState(() => initialLabel(shortcut, actionType));
  const [hotkey, setHotkey] = useState<string | null>(shortcut?.hotkey ?? null);
  const [action, setAction] = useState(() => initialAction(shortcut, actionType));
  const [overridesSystem, setOverridesSystem] = useState(shortcut?.overridesSystem ?? false);
  const [validationMessage, setValidationMessage] = useState<string | null>(null);

  function toDraft(): ShortcutDraft | null {
    const missing = missingFieldMessage(label, hotkey, action);
    setValidationMessage(missing);
    if (missing !== null || hotkey === null) {
      return null;
    }
    return { label: label.trim(), hotkey, action, overridesSystem };
  }

  return {
    isTool: actionType !== "pasteText",
    label,
    setLabel,
    hotkey,
    setHotkey,
    action,
    setAction,
    overridesSystem,
    setOverridesSystem,
    validationMessage,
    toDraft,
  };
}

export type ShortcutDraftState = ReturnType<typeof useShortcutDraft>;
