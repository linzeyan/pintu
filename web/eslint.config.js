import js from "@eslint/js";

/** @type {import('eslint').Linter.Config[]} */
export default [
  { ignores: ["dist", "node_modules", "pkg", "coverage"] },
  js.configs.recommended,
  {
    files: ["*.js"],
    languageOptions: {
      globals: {
        document: "readonly",
        navigator: "readonly",
        localStorage: "readonly",
        URL: "readonly",
        Worker: "readonly",
        Blob: "readonly",
        FileReader: "readonly",
        File: "readonly",
        Event: "readonly",
        setTimeout: "readonly",
        clearTimeout: "readonly",
      },
    },
  },
  {
    files: ["worker.js"],
    languageOptions: {
      globals: {
        self: "readonly",
      },
    },
  },
  {
    files: ["tests/**/*.js"],
    languageOptions: {
      globals: {
        describe: "readonly",
        it: "readonly",
        expect: "readonly",
        vi: "readonly",
        beforeEach: "readonly",
        afterEach: "readonly",
        document: "readonly",
        navigator: "readonly",
        localStorage: "readonly",
        URL: "readonly",
        Worker: "readonly",
        Blob: "readonly",
        FileReader: "readonly",
        File: "readonly",
        Event: "readonly",
        setTimeout: "readonly",
        clearTimeout: "readonly",
        Storage: "readonly",
        self: "readonly",
      },
    },
  },
  {
    rules: {
      "no-console": ["error", { allow: ["warn", "error"] }],
    },
  },
];
