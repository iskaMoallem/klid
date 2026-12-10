import type { Action } from "../bindings";
import { he } from "../i18n/he";

export function describeAction(action: Action): string {
  switch (action.type) {
    case "pasteText":
      return action.text;
    case "fixLayout":
      return he.actions.fixLayout;
  }
}

export function pastedText(action: Action | undefined): string {
  return action?.type === "pasteText" ? action.text : "";
}
