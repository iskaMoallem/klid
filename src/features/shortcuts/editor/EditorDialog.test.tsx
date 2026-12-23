import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { act, fireEvent, render, screen, waitFor } from "@testing-library/react";
import type { ReactElement } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";

import type { Shortcut } from "../../../bindings";
import { he } from "../../../i18n/he";
import { EditorDialog } from "./EditorDialog";

const commands = vi.hoisted(() => ({
  listKeys: vi.fn(),
  pauseHotkeys: vi.fn(),
  resumeHotkeys: vi.fn(),
  checkHotkey: vi.fn(),
  removeShortcut: vi.fn(),
  addShortcut: vi.fn(),
  updateShortcut: vi.fn(),
}));

type RecordedListener = (event: { payload: { hotkey: string } }) => void;

const recordedListeners = vi.hoisted(() => new Set<RecordedListener>());

vi.mock("../../../bindings", async (importOriginal) => {
  const bindings = await importOriginal<typeof import("../../../bindings")>();
  return {
    ...bindings,
    commands,
    events: {
      ...bindings.events,
      systemShortcutRecorded: {
        listen: (listener: RecordedListener) => {
          recordedListeners.add(listener);
          return Promise.resolve(() => recordedListeners.delete(listener));
        },
      },
    },
  };
});

function recordThroughWindows(hotkey: string) {
  recordedListeners.forEach((listener) => listener({ payload: { hotkey } }));
}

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

type Modifiers = { ctrlKey?: boolean; altKey?: boolean; shiftKey?: boolean; metaKey?: boolean };

async function record(code: string, modifiers: Modifiers) {
  await waitFor(() => expect(commands.listKeys).toHaveBeenCalled());
  const before = screen.getByRole("button", { name: new RegExp(he.recorder.record) }).textContent;
  await waitFor(() => {
    const recorder = screen.getByRole("button", { name: new RegExp(he.recorder.record) });
    fireEvent.click(recorder);
    fireEvent.keyDown(recorder, { code, ...modifiers });
    expect(recorder.textContent).not.toBe(before);
  });
}

function fillNewShortcut() {
  fireEvent.change(screen.getByLabelText(he.editor.label), { target: { value: "מייל" } });
  fireEvent.change(screen.getByLabelText(he.editor.text), { target: { value: "me@example.com" } });
}

function overrideQuestion(name: keyof typeof he.overrides.names) {
  return screen.queryByText(he.overrides.question(he.overrides.names[name]));
}

beforeEach(() => {
  vi.clearAllMocks();
  commands.listKeys.mockResolvedValue(["KeyT", "KeyV", "F23"]);
  commands.pauseHotkeys.mockResolvedValue(null);
  commands.resumeHotkeys.mockResolvedValue([]);
  commands.checkHotkey.mockResolvedValue(null);
  commands.removeShortcut.mockResolvedValue(null);
  commands.addShortcut.mockImplementation((draft: object) =>
    Promise.resolve({ id: "2", ...draft }),
  );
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

  it("asks before overriding a Windows shortcut, and saves the answer", async () => {
    renderDialog(<EditorDialog shortcut={null} actionType="pasteText" onClose={vi.fn()} />);
    fillNewShortcut();

    await record("KeyV", { metaKey: true });
    expect(overrideQuestion("clipboardHistory")).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: he.overrides.confirm }));
    fireEvent.click(screen.getByRole("button", { name: he.editor.save }));

    await waitFor(() => expect(commands.addShortcut).toHaveBeenCalled());
    expect(commands.addShortcut).toHaveBeenCalledWith({
      label: "מייל",
      hotkey: "Win+KeyV",
      action: { type: "pasteText", text: "me@example.com" },
      overridesSystem: true,
    });
    expect(commands.checkHotkey).not.toHaveBeenCalled();
  });

  it("goes back to the previous hotkey when overriding is declined", async () => {
    renderDialog(<EditorDialog shortcut={email} actionType="pasteText" onClose={vi.fn()} />);

    await record("KeyV", { metaKey: true });
    fireEvent.click(screen.getByRole("button", { name: he.overrides.decline }));

    expect(overrideQuestion("clipboardHistory")).toBeNull();
    expect(screen.getByText("Shift")).toBeTruthy();
  });

  it("does not save while the question is unanswered", async () => {
    renderDialog(<EditorDialog shortcut={null} actionType="pasteText" onClose={vi.fn()} />);
    fillNewShortcut();

    await record("KeyV", { metaKey: true });
    fireEvent.click(screen.getByRole("button", { name: he.editor.save }));

    expect(screen.getByRole("alert").textContent).toBe(he.overrides.unanswered);
    expect(commands.addShortcut).not.toHaveBeenCalled();
  });

  it("warns while recording that a hotkey is taken", async () => {
    commands.checkHotkey.mockRejectedValue({ kind: "HotkeyTaken", detail: "Ctrl+Alt+KeyT" });
    renderDialog(<EditorDialog shortcut={null} actionType="pasteText" onClose={vi.fn()} />);

    await record("KeyT", { ctrlKey: true, altKey: true });

    expect((await screen.findByRole("alert")).textContent).toBe(he.errors.HotkeyTaken);
    expect(commands.checkHotkey).toHaveBeenCalledWith("Ctrl+Alt+KeyT", null);
  });

  it("shows the Copilot key by name", async () => {
    renderDialog(<EditorDialog shortcut={null} actionType="pasteText" onClose={vi.fn()} />);

    await record("F23", { shiftKey: true, metaKey: true });

    expect(screen.getAllByText(he.overrides.names.copilotKey).length).toBeGreaterThan(0);
    expect(overrideQuestion("copilotKey")).toBeTruthy();
  });

  it("records a Windows shortcut that Windows would otherwise catch first", async () => {
    renderDialog(<EditorDialog shortcut={null} actionType="pasteText" onClose={vi.fn()} />);

    fireEvent.click(screen.getByRole("button", { name: new RegExp(he.recorder.record) }));
    await waitFor(() => expect(recordedListeners.size).toBe(1));
    act(() => recordThroughWindows("Shift+Win+F23"));

    expect(screen.getAllByText(he.overrides.names.copilotKey).length).toBeGreaterThan(0);
    expect(overrideQuestion("copilotKey")).toBeTruthy();
    await waitFor(() => expect(recordedListeners.size).toBe(0));
  });

  it("edits a tool without a name field or a delete button", () => {
    renderDialog(<EditorDialog shortcut={null} actionType="fixLayout" onClose={vi.fn()} />);

    expect(screen.getByRole("heading", { name: he.actions.types.fixLayout })).toBeTruthy();
    expect(screen.queryByLabelText(he.editor.label)).toBeNull();
    expect(screen.getByRole("switch", { name: he.actions.switchLanguage })).toBeTruthy();
    expect(screen.queryByRole("button", { name: he.editor.delete })).toBeNull();
  });
});
