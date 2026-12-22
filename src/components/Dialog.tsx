import { type ReactNode, type SyntheticEvent, useEffect, useRef } from "react";

import "./Dialog.css";

type DialogProps = {
  label: string;
  onClose: () => void;
  children: ReactNode;
};

export function Dialog({ label, onClose, children }: DialogProps) {
  const dialogRef = useRef<HTMLDialogElement>(null);

  useEffect(() => {
    const dialog = dialogRef.current;
    const opener = document.activeElement;
    dialog?.showModal();
    return () => {
      dialog?.close();
      if (opener instanceof HTMLElement) {
        opener.focus();
      }
    };
  }, []);

  function handleCancel(event: SyntheticEvent<HTMLDialogElement>) {
    event.preventDefault();
    onClose();
  }

  return (
    <dialog ref={dialogRef} className="dialog" aria-label={label} onCancel={handleCancel}>
      {children}
    </dialog>
  );
}
