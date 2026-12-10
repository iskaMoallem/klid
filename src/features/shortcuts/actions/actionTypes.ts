import type { Action, Shortcut } from "../../../bindings";
import { he } from "../../../i18n/he";

export type ActionType = Action["type"];

export type ActionOf<T extends ActionType> = Extract<Action, { type: T }>;

export type ToolType = Exclude<ActionType, "pasteText">;

const emptyActions: { [T in ActionType]: ActionOf<T> } = {
  pasteText: { type: "pasteText", text: "" },
  fixLayout: { type: "fixLayout", switchLanguage: false },
};

export const toolTypes = (Object.keys(emptyActions) as ActionType[]).filter(
  (type): type is ToolType => type !== "pasteText",
);

export function emptyAction(type: ActionType): Action {
  return emptyActions[type];
}

export function isPasteShortcut(shortcut: Shortcut): boolean {
  return shortcut.action.type === "pasteText";
}

export function actionProblem(action: Action): string | null {
  switch (action.type) {
    case "pasteText":
      return action.text === "" ? he.editor.missingText : null;
    case "fixLayout":
      return null;
  }
}
