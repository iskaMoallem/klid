import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";

import type { Preferences } from "../../bindings";
import { he } from "../../i18n/he";
import { WelcomeScreen } from "./WelcomeScreen";

const commands = vi.hoisted(() => ({
  getPreferences: vi.fn(),
  setPreferences: vi.fn(),
  addShortcut: vi.fn(),
  listShortcuts: vi.fn(),
  listKeys: vi.fn(),
  pauseHotkeys: vi.fn(),
  resumeHotkeys: vi.fn(),
  checkHotkey: vi.fn(),
}));

vi.mock("../../bindings", async (importOriginal) => ({
  ...(await importOriginal<typeof import("../../bindings")>()),
  commands,
}));

const firstRun: Preferences = {
  launchAtStartup: true,
  notifyOnClose: true,
  theme: "system",
  onboardingCompleted: false,
};

function renderWelcome(onFinish = vi.fn()) {
  const client = new QueryClient({
    defaultOptions: { queries: { retry: false }, mutations: { retry: false } },
  });
  render(
    <QueryClientProvider client={client}>
      <WelcomeScreen onFinish={onFinish} />
    </QueryClientProvider>,
  );
  return onFinish;
}

function click(name: string) {
  fireEvent.click(screen.getByRole("button", { name }));
}

function recordHotkey() {
  const recorder = screen.getByRole("button", { name: new RegExp(he.recorder.record) });
  fireEvent.click(recorder);
  fireEvent.keyDown(recorder, { code: "KeyA", ctrlKey: true, altKey: true });
}

beforeEach(() => {
  vi.clearAllMocks();
  let stored = firstRun;
  commands.getPreferences.mockImplementation(() => Promise.resolve(stored));
  commands.setPreferences.mockImplementation((preferences: Preferences) => {
    stored = preferences;
    return Promise.resolve(preferences);
  });
  commands.addShortcut.mockImplementation((draft: object) => Promise.resolve({ id: 1, ...draft }));
  commands.listShortcuts.mockResolvedValue([]);
  commands.listKeys.mockResolvedValue(["KeyA"]);
  commands.pauseHotkeys.mockResolvedValue(null);
  commands.resumeHotkeys.mockResolvedValue([]);
  commands.checkHotkey.mockResolvedValue(null);
});

describe("WelcomeScreen", () => {
  it("moves from the intro to the first shortcut", () => {
    renderWelcome();
    expect(screen.getByText(he.welcome.intro)).toBeTruthy();

    click(he.welcome.start);

    expect(screen.getByRole("heading", { name: he.welcome.firstShortcutTitle })).toBeTruthy();
  });

  it("skips the first shortcut without saving it", () => {
    renderWelcome();
    click(he.welcome.start);

    click(he.welcome.skip);

    expect(screen.getByRole("heading", { name: he.welcome.readyTitle })).toBeTruthy();
    expect(commands.addShortcut).not.toHaveBeenCalled();
  });

  it("explains what is missing instead of saving an empty shortcut", () => {
    renderWelcome();
    click(he.welcome.start);

    click(he.editor.save);

    expect(screen.getByRole("alert").textContent).toBe(he.editor.missingLabel);
    expect(commands.addShortcut).not.toHaveBeenCalled();
  });

  it("saves the first shortcut and moves on", async () => {
    renderWelcome();
    click(he.welcome.start);
    await waitFor(() => expect(commands.listKeys).toHaveBeenCalled());
    fireEvent.change(screen.getByLabelText(he.editor.label), { target: { value: "מייל" } });
    fireEvent.change(screen.getByLabelText(he.editor.text), {
      target: { value: "me@example.com" },
    });
    await waitFor(() => {
      recordHotkey();
      expect(screen.queryByText(he.recorder.empty)).toBeNull();
    });

    click(he.editor.save);

    await screen.findByRole("heading", { name: he.welcome.readyTitle });
    expect(commands.addShortcut).toHaveBeenCalledWith({
      label: "מייל",
      hotkey: "Ctrl+Alt+KeyA",
      action: { type: "pasteText", text: "me@example.com" },
      overridesSystem: false,
    });
  });

  it("completes onboarding with the chosen startup preference", async () => {
    const onFinish = renderWelcome();
    click(he.welcome.start);
    click(he.welcome.skip);
    fireEvent.click(await screen.findByRole("switch", { name: he.settings.launchAtStartup }));
    await waitFor(() => expect(commands.setPreferences).toHaveBeenCalledTimes(1));

    click(he.welcome.finish);

    await waitFor(() => expect(onFinish).toHaveBeenCalled());
    expect(commands.setPreferences).toHaveBeenLastCalledWith({
      ...firstRun,
      launchAtStartup: false,
      onboardingCompleted: true,
    });
  });
});
