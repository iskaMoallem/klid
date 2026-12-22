import type { ComponentType } from "react";

import { type ActionFormProps, actionForms } from "./actionForms";
import type { ActionOf, ActionType, SupportedAction } from "./actionTypes";

type ActionFormFieldsProps = {
  action: SupportedAction;
  onChange: (action: SupportedAction) => void;
};

function renderFields<T extends ActionType>(
  type: T,
  action: ActionOf<T>,
  onChange: (action: ActionOf<T>) => void,
) {
  const Fields: ComponentType<ActionFormProps<T>> = actionForms[type];
  return <Fields action={action} onChange={onChange} />;
}

export function ActionForm({ action, onChange }: ActionFormFieldsProps) {
  return renderFields(action.type, action, onChange);
}
