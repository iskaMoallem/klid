import { readdirSync } from "node:fs";
import js from "@eslint/js";
import prettier from "eslint-config-prettier";
import jsxA11y from "eslint-plugin-jsx-a11y-x";
import reactHooks from "eslint-plugin-react-hooks";
import reactRefresh from "eslint-plugin-react-refresh";
import globals from "globals";
import tseslint from "typescript-eslint";

const features = readdirSync("src/features", { withFileTypes: true })
  .filter((entry) => entry.isDirectory())
  .map((entry) => entry.name);

const restrictImports = (patterns) => ({
  "no-restricted-imports": ["error", { patterns }],
});

const componentBoundary = {
  files: ["src/components/**/*.{ts,tsx}"],
  rules: restrictImports([
    {
      regex: "^(\\.\\./)+(features|app)(/|$)",
      message: "Shared components do not depend on features or on the app shell.",
    },
  ]),
};

const featureBoundary = (feature) => {
  const others = features.filter((other) => other !== feature).join("|");
  return {
    files: [`src/features/${feature}/**/*.{ts,tsx}`],
    rules: restrictImports([
      {
        regex: `^(\\.\\./)+(features/)?(${others})/.+`,
        message: "Import another feature only through its index.ts.",
      },
    ]),
  };
};

export default tseslint.config(
  { ignores: ["dist", "src-tauri", "src/bindings.ts"] },
  {
    files: ["**/*.{ts,tsx}"],
    extends: [js.configs.recommended, ...tseslint.configs.strict, prettier],
    languageOptions: {
      ecmaVersion: 2022,
      globals: globals.browser,
    },
    plugins: {
      "react-hooks": reactHooks,
      "react-refresh": reactRefresh,
    },
    rules: {
      ...reactHooks.configs.recommended.rules,
      "react-refresh/only-export-components": ["warn", { allowConstantExport: true }],
    },
  },
  { files: ["src/**/*.tsx"], ...jsxA11y.configs.recommended },
  componentBoundary,
  ...features.map(featureBoundary),
);
