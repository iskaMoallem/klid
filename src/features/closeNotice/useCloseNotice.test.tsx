import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { renderHook, waitFor } from "@testing-library/react";
import type { ReactNode } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";

import type { Preferences } from "../../bindings";
import { usePreferences } from "../../hooks/usePreferences";
import { he } from "../../i18n/he";
import { useCloseNotice } from "./useCloseNotice";

const mocks = vi.hoisted(() => ({
  getPreferences: vi.fn(),
  sendNotification: vi.fn(),
  windowHiddenListeners: [] as (() => void)[],
}));

vi.mock("../../bindings", () => ({
  commands: { getPreferences: mocks.getPreferences },
  events: {
    windowHidden: {
      listen: (listener: () => void) => {
        mocks.windowHiddenListeners.push(listener);
        return Promise.resolve(() => undefined);
      },
    },
  },
}));

vi.mock("@tauri-apps/plugin-notification", () => ({
  sendNotification: mocks.sendNotification,
}));

function preferences(notifyOnClose: boolean): Preferences {
  return { launchAtStartup: true, notifyOnClose, theme: "system", onboardingCompleted: true };
}

function wrapper({ children }: { children: ReactNode }) {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return <QueryClientProvider client={client}>{children}</QueryClientProvider>;
}

function useLoadedCloseNotice() {
  useCloseNotice();
  return usePreferences().isSuccess;
}

async function renderLoaded() {
  const { result } = renderHook(useLoadedCloseNotice, { wrapper });
  await waitFor(() => expect(result.current).toBe(true));
}

function hideWindow() {
  mocks.windowHiddenListeners.forEach((listener) => listener());
}

beforeEach(() => {
  vi.clearAllMocks();
  mocks.windowHiddenListeners.length = 0;
});

describe("useCloseNotice", () => {
  it("shows the notice once, the first time the window is hidden", async () => {
    mocks.getPreferences.mockResolvedValue(preferences(true));
    await renderLoaded();

    hideWindow();
    hideWindow();

    expect(mocks.sendNotification).toHaveBeenCalledTimes(1);
    expect(mocks.sendNotification).toHaveBeenCalledWith({
      title: he.app.name,
      body: he.closeNotice,
    });
  });

  it("stays quiet when the notice is turned off", async () => {
    mocks.getPreferences.mockResolvedValue(preferences(false));
    await renderLoaded();

    hideWindow();

    expect(mocks.sendNotification).not.toHaveBeenCalled();
  });
});
