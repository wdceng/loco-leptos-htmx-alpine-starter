// ESLint for the non-Rust files: the JavaScript, the JSON and the
// stylesheet, `npm run lint`. Prettier (.prettierrc) formats the same files;
// ESLint's recommended sets carry no formatting rules, so the two never
// disagree. The editor checks the stylesheet as you type
// (.vscode/settings.json). As an islands app on this stack lints its own.
import css from "@eslint/css";
import js from "@eslint/js";
import json from "@eslint/json";
import { defineConfig } from "eslint/config";
import globals from "globals";
import { tailwind4 } from "tailwind-csstree";

export default defineConfig([
  {
    // Generated or not ours: the build output, the query cache SQLx
    // writes, Tauri's projects, npm's lock; htmx and Alpine in
    // public/vendor/ and axe-core in e2e/vendor/, their makers' minified
    // files; vendor/ the Leptos crates as published.
    ignores: [
      "public/vendor/**",
      "e2e/vendor/**",
      "vendor/**",
      "target/**",
      "src-tauri/target/**",
      "e2e/target/**",
      "src-tauri/gen/**",
      ".sqlx/**",
      "package-lock.json",
    ],
  },
  {
    // The hand-written helpers, public/js/ (htmx-islands.js,
    // safe-area.js), and the app's start page script
    // (src-tauri/offline/start.js): classic scripts in a page, its globals
    // and htmx's.
    files: ["**/*.{js,cjs}"],
    plugins: { js },
    extends: ["js/recommended"],
    languageOptions: {
      globals: { ...globals.browser, htmx: "readonly" },
      sourceType: "script",
    },
  },
  {
    // The ESLint config, the JS unit tests (tests/js/, `npm test`) and the
    // advisories' script (security/) are ES modules run by Node.
    files: ["**/*.mjs"],
    plugins: { js },
    extends: ["js/recommended"],
    languageOptions: {
      globals: globals.node,
      sourceType: "module",
    },
  },
  {
    // Strict JSON: package.json, Tauri's config.
    files: ["**/*.json"],
    ignores: [".vscode/**", ".zed/**", "jsconfig*.json"],
    plugins: { json },
    language: "json/json",
    extends: ["json/recommended"],
  },
  {
    // The editors' settings and TypeScript's config allow comments and
    // trailing commas.
    files: [".vscode/*.json", ".zed/*.json", "jsconfig*.json", "**/*.jsonc"],
    plugins: { json },
    language: "json/jsonc",
    extends: ["json/recommended"],
  },
  {
    // style/tailwind.css uses Tailwind v4 at-rules (@source, @theme, ...),
    // which plain CSS parsing flags as unknown; tailwind-csstree knows them.
    files: ["**/*.css"],
    plugins: { css },
    language: "css/css",
    languageOptions: {
      customSyntax: tailwind4,
    },
    extends: ["css/recommended"],
    rules: {
      // Custom properties declared inside `@theme` (Tailwind's token block)
      // are invisible to the rule's variable tracking, so `var(--color-x)`
      // would be reported as unknown. Tailwind itself fails the build on a
      // token that does not exist.
      "css/no-invalid-properties": ["error", { allowUnknownVariables: true }],
    },
  },
]);
