import { defineConfig } from "vitest/config";

export default defineConfig({
  test: {
    environment: "jsdom",
    globals: true,
    coverage: {
      provider: "v8",
      include: ["main.js", "worker.js"],
      // Lines that are truly unreachable in jsdom (Worker global scope check
      // in worker.js, and dynamic import paths) are excluded.
      reporter: ["text", "lcov"],
      thresholds: {
        lines: 95,
        functions: 95,
        branches: 90,
      },
    },
  },
});
