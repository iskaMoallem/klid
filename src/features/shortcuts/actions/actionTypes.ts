import type { Action, Shortcut } from "../../../bindings";
import { he } from "../../../i18n/he";

export type SupportedAction = Exclude<Action, { type: "unsupported" }>;

export type ActionType = SupportedAction["type"];

export type ActionOf<T extends ActionType> = Extract<SupportedAction, { type: T }>;

export type ToolType = Exclude<ActionType, "pasteText">;

const emptyActions: { [T in ActionType]: ActionOf<T> } = {
  pasteText: { type: "pasteText", text: "" },
  fixLayout: { type: "fixLayout", switchLanguage: false },
};

export const actionTypes = Object.keys(emptyActions) as ActionType[];

export const toolTypes = actionTypes.filter((type): type is ToolType => type !== "pasteText");

export function emptyAction(type: ActionType): SupportedAction {
  return emptyActions[type];
}

export function isSupported(action: Action): action is SupportedAction {
  return action.type !== "unsupported";
}

export function isListedShortcut(shortcut: Shortcut): boolean {
  return shortcut.action.type === "pasteText" || !isSupported(shortcut.action);
}

export function actionProblem(action: SupportedAction): string | null {
  switch (action.type) {
    case "pasteText":
      return action.text === "" ? he.editor.missingText : null;
    case "fixLayout":
      return null;
  }
}
