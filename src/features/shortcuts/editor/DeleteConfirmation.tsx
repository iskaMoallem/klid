import { Button } from "../../../components/Button";
import { he } from "../../../i18n/he";

type DeleteConfirmationProps = {
  label: string;
  isBusy: boolean;
  onConfirm: () => void;
  onCancel: () => void;
};

export function DeleteConfirmation({
  label,
  isBusy,
  onConfirm,
  onCancel,
}: DeleteConfirmationProps) {
  return (
    <div className="editor-dialog__confirm" role="group" aria-label={he.editor.delete}>
      <p className="editor-dialog__confirm-text">{he.editor.confirmDelete(label)}</p>
      <div className="editor-dialog__actions">
        <Button variant="danger" disabled={isBusy} onClick={onConfirm}>
          {he.editor.confirmDeleteAction}
        </Button>
        <Button onClick={onCancel}>{he.editor.keep}</Button>
      </div>
    </div>
  );
}
