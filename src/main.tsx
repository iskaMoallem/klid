import { StrictMode } from "react";
import { createRoot } from "react-dom/client";

import { App } from "./app/App";
import { applyTheme } from "./app/theme/applyTheme";
import { resolveTheme } from "./app/theme/resolveTheme";
import { systemPrefersDark } from "./app/theme/systemTheme";
import "./styles/tokens.css";
import "./styles/global.css";

applyTheme(resolveTheme("system", systemPrefersDark()));

const root = document.getElementById("root");

if (root !== null) {
  createRoot(root).render(
    <StrictMode>
      <App />
    </StrictMode>,
  );
}
