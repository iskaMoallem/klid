import type { ReactElement } from "react";

import type { Action } from "../../../bindings";
import { FixLayoutFields } from "./FixLayoutFields";
import { PasteTextFields } from "./PasteTextFields";

type ActionFieldsProps = {
  action: Action;
  onChange: (action: Action) => void;
};

export function ActionFields({ action, onChange }: ActionFieldsProps): ReactElement {
  switch (action.type) {
    case "pasteText":
      return <PasteTextFields action={action} onChange={onChange} />;
    case "fixLayout":
      return <FixLayoutFields action={action} onChange={onChange} />;
  }
}
