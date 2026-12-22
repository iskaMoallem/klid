import { useMutation } from "@tanstack/react-query";
import { useState } from "react";

import {
  commands,
  type Shortcut,
  type ShortcutDraft,
  type SystemShortcutName,
} from "../../../bindings";
import { he } from "../../../i18n/he";
import { errorMessage } from "../../../lib/errorMessage";
import { systemShortcutName } from "../../../lib/systemShortcuts";
import {
  type ActionType,
  type SupportedAction,
  actionProblem,
  emptyAction,
  isSupported,
} from "../actions/actionTypes";

type HotkeyChoice = {
  hotkey: string | null;
  overridesSystem: boolean;
};

type PendingOverride = {
  name: SystemShortcutName;
  previous: HotkeyChoice;
};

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
  pendingOverride: PendingOverride | null,
): string | null {
  if (label.trim() === "") {
    return he.editor.missingLabel;
  }
  if (hotkey === null) {
    return he.editor.missingHotkey;
  }
  if (pendingOverride !== null) {
    return he.overrides.unanswered;
  }
  return actionProblem(action);
}

export function useShortcutDraft(shortcut: Shortcut | null, actionType: ActionType) {
  const [label, setLabel] = useState(() => initialLabel(shortcut, actionType));
  const [choice, setChoice] = useState<HotkeyChoice>({
    hotkey: shortcut?.hotkey ?? null,
    overridesSystem: shortcut?.overridesSystem ?? false,
  });
  const [pendingOverride, setPendingOverride] = useState<PendingOverride | null>(null);
  const [action, setAction] = useState(() => initialAction(shortcut, actionType));
  const [validationMessage, setValidationMessage] = useState<string | null>(null);
  const check = useMutation({
    mutationFn: (hotkey: string) => commands.checkHotkey(hotkey, shortcut?.id ?? null),
  });

  function recordHotkey(hotkey: string) {
    check.reset();
    if (hotkey === choice.hotkey) {
      return;
    }
    const name = systemShortcutName(hotkey);
    setPendingOverride(
      name === null ? null : { name, previous: pendingOverride?.previous ?? choice },
    );
    setChoice({ hotkey, overridesSystem: false });
    if (name === null) {
      check.mutate(hotkey);
    }
  }

  function confirmOverride() {
    setChoice((current) => ({ ...current, overridesSystem: true }));
    setPendingOverride(null);
  }

  function declineOverride() {
    if (pendingOverride !== null) {
      setChoice(pendingOverride.previous);
    }
    setPendingOverride(null);
  }

  function toDraft(): ShortcutDraft | null {
    const missing = missingFieldMessage(label, choice.hotkey, action, pendingOverride);
    setValidationMessage(missing);
    if (missing !== null || choice.hotkey === null) {
      return null;
    }
    return {
      label: label.trim(),
      hotkey: choice.hotkey,
      action,
      overridesSystem: choice.overridesSystem,
    };
  }

  return {
    isTool: actionType !== "pasteText",
    label,
    setLabel,
    hotkey: choice.hotkey,
    overridesSystem: choice.overridesSystem,
    overriddenName:
      choice.overridesSystem && choice.hotkey !== null ? systemShortcutName(choice.hotkey) : null,
    pendingOverride: pendingOverride?.name ?? null,
    recordHotkey,
    confirmOverride,
    declineOverride,
    hotkeyProblem: check.isError ? errorMessage(check.error) : null,
    action,
    setAction,
    validationMessage,
    toDraft,
  };
}

export type ShortcutDraftState = ReturnType<typeof useShortcutDraft>;
