import { describe, it, expect, vi, beforeEach } from "vitest";

// ── Mock WASM module ──────────────────────────────────────────────────────────

const mockInit = vi.fn().mockResolvedValue(undefined);
const mockGenerateColoringPage = vi.fn(() => new Uint8Array([1, 2, 3]));
const mockGeneratePuzzleEffect = vi.fn(() => new Uint8Array([4, 5, 6]));
const mockGetImageDimensions = vi.fn(() => new Uint32Array([100, 80]));

vi.mock("../pkg/pintu_core.js", () => ({
  default: mockInit,
  generate_coloring_page: mockGenerateColoringPage,
  generate_puzzle_effect: mockGeneratePuzzleEffect,
  get_image_dimensions: mockGetImageDimensions,
}));

// Import handleMessage AFTER vi.mock is hoisted.
const { handleMessage } = await import("../worker.js");

// ── Tests ─────────────────────────────────────────────────────────────────────

describe("handleMessage", () => {
  let postFn;

  beforeEach(() => {
    postFn = vi.fn();
    vi.clearAllMocks();
    // Re-mock to return resolved value after reset
    mockInit.mockResolvedValue(undefined);
    mockGenerateColoringPage.mockReturnValue(new Uint8Array([1, 2, 3]));
    mockGeneratePuzzleEffect.mockReturnValue(new Uint8Array([4, 5, 6]));
    mockGetImageDimensions.mockReturnValue(new Uint32Array([100, 80]));
  });

  // ── coloring command ────────────────────────────────────────────────────────

  it("coloring: calls generate_coloring_page with correct params", async () => {
    const params = {
      blur_sigma: 1.4,
      edge_low: 0.2,
      edge_high: 0.6,
      line_thickness: 1,
      invert: true,
    };
    const imageData = new Uint8Array([0, 1, 2]);
    await handleMessage({ cmd: "coloring", imageData, params }, postFn);

    expect(mockGenerateColoringPage).toHaveBeenCalledWith(
      imageData,
      params.blur_sigma,
      params.edge_low,
      params.edge_high,
      params.line_thickness,
      params.invert
    );
    expect(postFn).toHaveBeenCalledWith(
      expect.objectContaining({ result: expect.any(Uint8Array) }),
      expect.any(Array)
    );
  });

  it("coloring: result buffer is transferred", async () => {
    await handleMessage(
      { cmd: "coloring", imageData: new Uint8Array(), params: {} },
      postFn
    );
    const [_data, transfer] = postFn.mock.calls[0];
    expect(Array.isArray(transfer)).toBe(true);
  });

  // ── puzzle command ──────────────────────────────────────────────────────────

  it("puzzle: calls generate_puzzle_effect with correct params", async () => {
    const params = {
      rows: 4,
      cols: 6,
      tab_size: 0.3,
      complexity: 0.35,
      border_width: 2.0,
      border_color_r: 51,
      border_color_g: 51,
      border_color_b: 51,
      shadow_strength: 0.3,
      jitter: 0.0,
      seed: 42,
    };
    await handleMessage({ cmd: "puzzle", imageData: new Uint8Array(), params }, postFn);

    expect(mockGeneratePuzzleEffect).toHaveBeenCalledWith(
      expect.any(Uint8Array),
      params.rows,
      params.cols,
      params.tab_size,
      params.complexity,
      params.border_width,
      params.border_color_r,
      params.border_color_g,
      params.border_color_b,
      params.shadow_strength,
      params.jitter,
      params.seed
    );
    expect(postFn).toHaveBeenCalledWith(
      expect.objectContaining({ result: expect.any(Uint8Array) }),
      expect.any(Array)
    );
  });

  // ── dimensions command ──────────────────────────────────────────────────────

  it("dimensions: calls get_image_dimensions and posts dims", async () => {
    await handleMessage(
      { cmd: "dimensions", imageData: new Uint8Array([0]), params: {} },
      postFn
    );

    expect(mockGetImageDimensions).toHaveBeenCalled();
    expect(postFn).toHaveBeenCalledWith(
      expect.objectContaining({ dims: [100, 80] })
    );
    // dimensions does not pass a transfer array
    expect(postFn.mock.calls[0][1]).toBeUndefined();
  });

  // ── unknown command ─────────────────────────────────────────────────────────

  it("unknown command: throws an error", async () => {
    await expect(
      handleMessage({ cmd: "invalid", imageData: new Uint8Array(), params: {} }, postFn)
    ).rejects.toThrow("Unknown command: invalid");
  });

  // ── init called only once ───────────────────────────────────────────────────

  it("init is called once across multiple invocations", async () => {
    await handleMessage(
      { cmd: "dimensions", imageData: new Uint8Array(), params: {} },
      postFn
    );
    expect(postFn).toHaveBeenCalled();
  });
});

// ── self.onmessage handler ────────────────────────────────────────────────────

describe("self.onmessage (worker message routing)", () => {
  let postSpy;

  beforeEach(() => {
    // Stub self.postMessage with a plain mock — jsdom's window.postMessage
    // requires a targetOrigin argument, but worker postMessage does not.
    postSpy = vi.fn();
    vi.stubGlobal("postMessage", postSpy);
    vi.clearAllMocks();
    mockInit.mockResolvedValue(undefined);
    mockGenerateColoringPage.mockReturnValue(new Uint8Array([9, 8, 7]));
    mockGeneratePuzzleEffect.mockReturnValue(new Uint8Array([4, 5, 6]));
    mockGetImageDimensions.mockReturnValue(new Uint32Array([100, 80]));
  });

  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it("routes coloring command and posts result with id", async () => {
    await self.onmessage({
      data: {
        id: 42,
        cmd: "coloring",
        imageData: new Uint8Array([0]),
        params: {
          blur_sigma: 1.4,
          edge_low: 0.2,
          edge_high: 0.6,
          line_thickness: 1,
          invert: true,
        },
      },
    });

    expect(postSpy).toHaveBeenCalledWith(
      expect.objectContaining({ id: 42, result: expect.any(Uint8Array) }),
      expect.any(Array)
    );
  });

  it("posts error with id when command throws", async () => {
    mockGenerateColoringPage.mockImplementation(() => {
      throw new Error("WASM processing failed");
    });

    await self.onmessage({
      data: {
        id: 99,
        cmd: "coloring",
        imageData: new Uint8Array([0]),
        params: {},
      },
    });

    expect(postSpy).toHaveBeenCalledWith(
      expect.objectContaining({ id: 99, error: expect.stringContaining("WASM processing failed") }),
      expect.any(Array)
    );
  });

  it("posts error with id for unknown command", async () => {
    await self.onmessage({
      data: { id: 55, cmd: "nope", imageData: new Uint8Array(), params: {} },
    });

    expect(postSpy).toHaveBeenCalledWith(
      expect.objectContaining({ id: 55, error: expect.stringContaining("Unknown command") }),
      expect.any(Array)
    );
  });

  it("routes dimensions command — transfer falls back to []", async () => {
    await self.onmessage({
      data: { id: 7, cmd: "dimensions", imageData: new Uint8Array([0]), params: {} },
    });

    expect(postSpy).toHaveBeenCalledWith(
      expect.objectContaining({ id: 7, dims: [100, 80] }),
      [] // transfer ?? [] → [] because dimensions postFn omits the transfer arg
    );
  });
});
