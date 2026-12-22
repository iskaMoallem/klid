import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import type { ReactElement } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";

import type { Shortcut } from "../../../bindings";
import { he } from "../../../i18n/he";
import { EditorDialog } from "./EditorDialog";

const commands = vi.hoisted(() => ({
  listKeys: vi.fn(),
  removeShortcut: vi.fn(),
  addShortcut: vi.fn(),
  updateShortcut: vi.fn(),
}));

vi.mock("../../../bindings", () => ({ commands }));

const email: Shortcut = {
  id: "fada6093-4e98-4d90-b476-f43ce9e09504",
  label: "מייל",
  hotkey: "Ctrl+Shift+Digit2",
  action: { type: "pasteText", text: "name@example.com" },
  isEnabled: true,
  overridesSystem: false,
};

function renderDialog(dialog: ReactElement) {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return render(<QueryClientProvider client={client}>{dialog}</QueryClientProvider>);
}

beforeEach(() => {
  vi.clearAllMocks();
  commands.listKeys.mockResolvedValue([]);
  commands.removeShortcut.mockResolvedValue(null);
});

describe("EditorDialog", () => {
  it("opens empty for a new shortcut, without a delete button", () => {
    renderDialog(<EditorDialog shortcut={null} actionType="pasteText" onClose={vi.fn()} />);

    expect(screen.getByRole("heading", { name: he.editor.newTitle })).toBeTruthy();
    expect(screen.getByLabelText<HTMLInputElement>(he.editor.label).value).toBe("");
    expect(screen.getByLabelText<HTMLTextAreaElement>(he.editor.text).value).toBe("");
    expect(screen.getByText(he.recorder.empty)).toBeTruthy();
    expect(screen.queryByRole("button", { name: he.editor.delete })).toBeNull();
  });

  it("opens filled with the shortcut being edited", () => {
    renderDialog(<EditorDialog shortcut={email} actionType="pasteText" onClose={vi.fn()} />);

    expect(screen.getByRole("heading", { name: he.editor.editTitle })).toBeTruthy();
    expect(screen.getByLabelText<HTMLInputElement>(he.editor.label).value).toBe("מייל");
    expect(screen.getByLabelText<HTMLTextAreaElement>(he.editor.text).value).toBe(
      "name@example.com",
    );
    expect(screen.getByText("Shift")).toBeTruthy();
  });

  it("deletes only after the deletion is confirmed", async () => {
    const onClose = vi.fn();
    renderDialog(<EditorDialog shortcut={email} actionType="pasteText" onClose={onClose} />);

    fireEvent.click(screen.getByRole("button", { name: he.editor.delete }));

    expect(commands.removeShortcut).not.toHaveBeenCalled();
    expect(screen.getByText(he.editor.confirmDelete("מייל"))).toBeTruthy();

    fireEvent.click(screen.getByRole("button", { name: he.editor.confirmDeleteAction }));

    await waitFor(() => expect(onClose).toHaveBeenCalledOnce());
    expect(commands.removeShortcut).toHaveBeenCalledWith(email.id);
  });

  it("keeps the shortcut when the deletion is called off", () => {
    renderDialog(<EditorDialog shortcut={email} actionType="pasteText" onClose={vi.fn()} />);

    fireEvent.click(screen.getByRole("button", { name: he.editor.delete }));
    fireEvent.click(screen.getByRole("button", { name: he.editor.keep }));

    expect(commands.removeShortcut).not.toHaveBeenCalled();
    expect(screen.getByRole("button", { name: he.editor.delete })).toBeTruthy();
  });

  it("edits a tool without a name field or a delete button", () => {
    renderDialog(<EditorDialog shortcut={null} actionType="fixLayout" onClose={vi.fn()} />);

    expect(screen.getByRole("heading", { name: he.actions.types.fixLayout })).toBeTruthy();
    expect(screen.queryByLabelText(he.editor.label)).toBeNull();
    expect(screen.getByRole("switch", { name: he.actions.switchLanguage })).toBeTruthy();
    expect(screen.queryByRole("button", { name: he.editor.delete })).toBeNull();
  });
});
