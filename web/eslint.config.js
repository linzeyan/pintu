import js from "@eslint/js";
import globals from "globals";

export default [
  { ignores: ["dist", "pkg", "coverage"] },
  js.configs.recommended,
  { languageOptions: { globals: { ...globals.browser, ...globals.worker } } },
  { files: ["tests/**", "*.config.js"], languageOptions: { globals: globals.node } },
];
