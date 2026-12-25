import { defineConfig } from "vitest/config";

export default defineConfig({
  test: {
    environment: "jsdom",
    coverage: {
      provider: "v8",
      include: ["app.js", "i18n.js", "render.js", "worker.js"],
      thresholds: { statements: 90, branches: 90, functions: 90, lines: 90 },
    },
  },
});
