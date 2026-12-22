import type { Action } from "../../../bindings";
import { he } from "../../../i18n/he";

export function describeAction(action: Action): string {
  switch (action.type) {
    case "pasteText":
      return he.actions.pastes(action.text);
    case "fixLayout":
      return he.actions.fixLayout;
    case "unsupported":
      return he.actions.unsupported;
  }
}
