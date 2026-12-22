import { render, screen } from "@testing-library/react";
import { MemoryRouter } from "react-router";
import { describe, expect, it } from "vitest";

import type { AppRoute } from "../routes";
import { Sidebar } from "./Sidebar";

function Blank() {
  return null;
}

const testRoutes: readonly AppRoute[] = [
  { path: "/", label: "ראשון", Icon: Blank, Page: Blank },
  { path: "/second", label: "שני", Icon: Blank, Page: Blank },
  { path: "/third", label: "שלישי", Icon: Blank, Page: Blank },
];

function renderSidebar(currentPath: string) {
  render(
    <MemoryRouter initialEntries={[currentPath]}>
      <Sidebar routes={testRoutes} />
    </MemoryRouter>,
  );
  return screen.getAllByRole("link");
}

describe("Sidebar", () => {
  it("shows one link for every route", () => {
    const links = renderSidebar("/");
    expect(links.map((link) => link.textContent)).toEqual(["ראשון", "שני", "שלישי"]);
  });

  it("marks only the current route as the current page", () => {
    const current = renderSidebar("/second").filter(
      (link) => link.getAttribute("aria-current") === "page",
    );
    expect(current.map((link) => link.textContent)).toEqual(["שני"]);
  });
});
