import { readFileSync } from "node:fs";
import { beforeAll, describe, expect, it, vi } from "vitest";

const CORE = readFileSync("pkg/pintu_core_bg.wasm");
const replies = [];
let photo;

class FakeCanvas {
  constructor(width, height) {
    Object.assign(this, { width, height });
  }

  getContext() {
    return {
      fillRect: () => {},
      drawImage: () => {},
      getImageData: (x, y, width, height) => {
        const data = new Uint8ClampedArray(width * height * 4);
        for (let i = 0; i < width * height; i += 1) {
          const light = i % width < width / 2 ? 230 : 60;
          data.set([light, light, light, 255], i * 4);
        }
        return { data };
      },
      putImageData: ({ data }, x, y) => {
        this.data ??= new Uint8ClampedArray(this.width * this.height * 4);
        this.data.set(data, y * this.width * 4);
      },
    };
  }

  transferToImageBitmap() {
    return { width: this.width, height: this.height, data: this.data };
  }

  convertToBlob() {
    return Promise.resolve({ width: this.width, height: this.height });
  }
}

const post = async (message) => {
  const id = replies.length + 1;
  const count = replies.length;
  self.onmessage({ data: { id, ...message } });
  await vi.waitFor(() => expect(replies).toHaveLength(count + 1), 10000);
  return replies.at(-1);
};

const COLORING = { mode: "coloring", options: { detail: 1, line: 1 } };
const PUZZLE = {
  mode: "puzzle",
  options: { pieces: 3, wobble: 0.04, depth: 0.5, line: 0, color: "#ff0000", seed: 7 },
};

beforeAll(async () => {
  vi.stubGlobal("OffscreenCanvas", FakeCanvas);
  vi.stubGlobal(
    "ImageData",
    class {
      constructor(data, width, height) {
        Object.assign(this, { data, width, height });
      }
    },
  );
  vi.stubGlobal("createImageBitmap", async (file) => {
    if (file.broken) throw new Error("cannot decode");
    return { ...file, close: () => {} };
  });
  vi.stubGlobal("fetch", async () => {
    return new Response(CORE, { headers: { "Content-Type": "application/wasm" } });
  });
  self.postMessage = (reply) => replies.push(reply);
  await import("../worker.js");
  photo = { width: 320, height: 200 };
});

describe("worker", () => {
  it("draws a colouring page with a line where the photo changes and white paper elsewhere", async () => {
    expect(await post({ file: photo })).not.toHaveProperty("error");
    const { bitmap } = (await post({ request: { ...COLORING, full: false } })).result;
    expect(bitmap.width).toBe(1600);
    expect(bitmap.width / bitmap.height).toBeCloseTo(320 / 200, 2);
    const shade = (x) => bitmap.data[(500 * 1600 + x) * 4];
    expect(shade(400)).toBe(255);
    expect(shade(1200)).toBe(255);
    const middle = Array.from({ length: 40 }, (_, i) => shade(780 + i));
    expect(Math.min(...middle)).toBeLessThan(40);
  });

  it("saves a colouring page that fills A4 at 300 dpi", async () => {
    const { result } = await post({ request: { ...COLORING, full: true } });
    expect(result.width).toBe(3508);
    expect(result.blob).toBeTruthy();
  });

  it("cuts the pieces it says it cuts, in the chosen colour", async () => {
    const { bitmap, grid } = (await post({ request: { ...PUZZLE, full: false } })).result;
    expect(grid.count).toBe(grid.cols * grid.rows);
    expect(Math.abs(grid.count - 48)).toBeLessThan(8);
    let red = 0;
    for (let i = 0; i < bitmap.data.length; i += 4) {
      if (bitmap.data[i] > 150 && bitmap.data[i + 1] < 60) red += 1;
    }
    expect(red).toBeGreaterThan(200);
  });

  it("handles a photo of any shape", async () => {
    for (const [width, height] of [
      [1, 1],
      [3, 900],
      [2000, 2],
    ]) {
      await post({ file: { width, height } });
      for (const request of [COLORING, PUZZLE]) {
        expect(await post({ request: { ...request, full: false } })).not.toHaveProperty("error");
      }
    }
  });

  it("shrinks a photo too large for a phone's memory", async () => {
    await post({ file: { width: 8192, height: 1024 } });
    const { result } = await post({ request: { ...PUZZLE, full: true } });
    expect([result.width, result.height]).toEqual([4096, 512]);
  });

  it("keeps the last photo when the next file is not a picture", async () => {
    await post({ file: photo });
    expect((await post({ file: { broken: true } })).error).toContain("cannot decode");
    const { result } = await post({ request: { ...PUZZLE, full: true } });
    expect([result.width, result.height]).toEqual([320, 200]);
  });

  it("answers in the order asked, however long a photo takes to decode", async () => {
    replies.length = 0;
    self.onmessage({ data: { id: 1, file: photo } });
    self.onmessage({ data: { id: 2, request: { ...PUZZLE, full: false } } });
    self.onmessage({ data: { id: 3, file: { broken: true } } });
    await vi.waitFor(() => expect(replies).toHaveLength(3));
    expect(replies.map(({ id }) => id)).toEqual([1, 2, 3]);
  });
});
