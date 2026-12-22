import type { ReactElement } from "react";

import type { SupportedAction } from "./actionTypes";
import { FixLayoutFields } from "./FixLayoutFields";
import { PasteTextFields } from "./PasteTextFields";

type ActionFieldsProps = {
  action: SupportedAction;
  onChange: (action: SupportedAction) => void;
};

export function ActionFields({ action, onChange }: ActionFieldsProps): ReactElement {
  switch (action.type) {
    case "pasteText":
      return <PasteTextFields action={action} onChange={onChange} />;
    case "fixLayout":
      return <FixLayoutFields action={action} onChange={onChange} />;
  }
}
