import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";

import { he } from "../../i18n/he";
import { LICENSE_URL, SOURCE_URL } from "../../lib/links";
import { AboutPage } from "./AboutPage";

const tauri = vi.hoisted(() => ({ getVersion: vi.fn(), openUrl: vi.fn() }));

vi.mock("@tauri-apps/api/app", () => ({ getVersion: tauri.getVersion }));
vi.mock("@tauri-apps/plugin-opener", () => ({ openUrl: tauri.openUrl }));

function renderPage() {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  render(
    <QueryClientProvider client={client}>
      <AboutPage />
    </QueryClientProvider>,
  );
}

beforeEach(() => {
  vi.clearAllMocks();
  tauri.getVersion.mockResolvedValue("0.1.0");
  tauri.openUrl.mockResolvedValue(undefined);
});

describe("AboutPage", () => {
  it("shows the installed version", async () => {
    renderPage();

    expect(await screen.findByText(he.about.version("0.1.0"))).toBeTruthy();
  });

  it("opens the links in the browser, not in the window", async () => {
    renderPage();
    const source = screen.getByRole("link", { name: he.about.source });

    const navigated = fireEvent.click(source);
    fireEvent.click(screen.getByRole("link", { name: he.about.license }));

    expect(navigated).toBe(false);
    await waitFor(() => expect(tauri.openUrl).toHaveBeenCalledTimes(2));
    expect(tauri.openUrl.mock.calls).toEqual([[SOURCE_URL], [LICENSE_URL]]);
  });
});
