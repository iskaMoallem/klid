import type { ComponentType } from "react";

import type { ActionOf, ActionType } from "./actionTypes";
import { FixLayoutFields } from "./FixLayoutFields";
import { PasteTextFields } from "./PasteTextFields";

export type ActionFormProps<T extends ActionType> = {
  action: ActionOf<T>;
  onChange: (action: ActionOf<T>) => void;
};

export const actionForms: { [T in ActionType]: ComponentType<ActionFormProps<T>> } = {
  pasteText: PasteTextFields,
  fixLayout: FixLayoutFields,
};
