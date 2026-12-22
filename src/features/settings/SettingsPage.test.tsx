import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";

import type { Preferences } from "../../bindings";
import { he } from "../../i18n/he";
import { SettingsPage } from "./SettingsPage";

const commands = vi.hoisted(() => ({
  getPreferences: vi.fn(),
  setPreferences: vi.fn(),
  openSettingsFolder: vi.fn(),
}));

vi.mock("../../bindings", () => ({ commands }));

const saved: Preferences = {
  launchAtStartup: true,
  notifyOnClose: true,
  theme: "system",
  onboardingCompleted: true,
};

function renderPage() {
  const client = new QueryClient({
    defaultOptions: { queries: { retry: false }, mutations: { retry: false } },
  });
  render(
    <QueryClientProvider client={client}>
      <SettingsPage />
    </QueryClientProvider>,
  );
}

function themeOption(theme: keyof typeof he.settings.themes) {
  return screen.getByRole<HTMLInputElement>("radio", { name: he.settings.themes[theme] });
}

beforeEach(() => {
  vi.clearAllMocks();
  let stored = saved;
  commands.getPreferences.mockImplementation(() => Promise.resolve(stored));
  commands.setPreferences.mockImplementation((preferences: Preferences) => {
    stored = preferences;
    return Promise.resolve(preferences);
  });
  commands.openSettingsFolder.mockResolvedValue(null);
});

describe("SettingsPage", () => {
  it("shows the saved preferences", async () => {
    renderPage();

    const startup = await screen.findByRole("switch", { name: he.settings.launchAtStartup });
    expect(startup.getAttribute("aria-checked")).toBe("true");
    expect(themeOption("system").checked).toBe(true);
  });

  it("saves a change at once, keeping the other preferences", async () => {
    renderPage();

    fireEvent.click(await screen.findByRole("radio", { name: he.settings.themes.dark }));

    await waitFor(() =>
      expect(commands.setPreferences).toHaveBeenCalledWith({ ...saved, theme: "dark" }),
    );
    await waitFor(() => expect(themeOption("dark").checked).toBe(true));
  });

  it("puts the previous value back and explains when saving fails", async () => {
    commands.setPreferences.mockRejectedValue({ kind: "Storage", detail: "disk full" });
    renderPage();

    fireEvent.click(await screen.findByRole("switch", { name: he.settings.notifyOnClose }));

    expect(await screen.findByRole("alert")).toHaveProperty("textContent", he.errors.Storage);
    expect(
      screen.getByRole("switch", { name: he.settings.notifyOnClose }).getAttribute("aria-checked"),
    ).toBe("true");
  });

  it("opens the settings folder through Klid, not from a path in the page", async () => {
    renderPage();

    fireEvent.click(await screen.findByRole("button", { name: he.settings.open }));

    await waitFor(() => expect(commands.openSettingsFolder).toHaveBeenCalledWith());
  });
});
