import { fireEvent, render, screen } from "@testing-library/react";
import { useState } from "react";
import { describe, expect, it, vi } from "vitest";

import { Dialog } from "./Dialog";

function Opener() {
  const [isOpen, setIsOpen] = useState(false);
  return (
    <>
      <button type="button" onClick={() => setIsOpen(true)}>
        open
      </button>
      {isOpen && (
        <Dialog label="test" onClose={() => setIsOpen(false)}>
          <button type="button">inside</button>
        </Dialog>
      )}
    </>
  );
}

describe("Dialog", () => {
  it("asks to close when Esc cancels it", () => {
    const onClose = vi.fn();
    render(
      <Dialog label="test" onClose={onClose}>
        content
      </Dialog>,
    );

    fireEvent(screen.getByRole("dialog"), new Event("cancel", { cancelable: true }));

    expect(onClose).toHaveBeenCalledOnce();
  });

  it("returns focus to the button that opened it", () => {
    render(<Opener />);
    const opener = screen.getByRole("button", { name: "open" });
    opener.focus();

    fireEvent.click(opener);
    screen.getByRole("button", { name: "inside" }).focus();
    fireEvent(screen.getByRole("dialog"), new Event("cancel", { cancelable: true }));

    expect(document.activeElement).toBe(opener);
  });
});
