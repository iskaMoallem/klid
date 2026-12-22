import { renderToStaticMarkup } from "react-dom/server";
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

type RenderedLink = { label: string; isCurrent: boolean };

function renderLinks(currentPath: string): RenderedLink[] {
  const markup = renderToStaticMarkup(
    <MemoryRouter initialEntries={[currentPath]}>
      <Sidebar routes={testRoutes} />
    </MemoryRouter>,
  );
  return [...markup.matchAll(/<a([^>]*)>(.*?)<\/a>/g)].map(([, attributes, label]) => ({
    label,
    isCurrent: attributes.includes('aria-current="page"'),
  }));
}

describe("Sidebar", () => {
  it("shows one link for every route", () => {
    expect(renderLinks("/").map((link) => link.label)).toEqual(["ראשון", "שני", "שלישי"]);
  });

  it("marks only the current route as the current page", () => {
    const current = renderLinks("/second").filter((link) => link.isCurrent);
    expect(current.map((link) => link.label)).toEqual(["שני"]);
  });
});
