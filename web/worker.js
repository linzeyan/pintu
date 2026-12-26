import init, { Studio } from "./pkg/pintu_core.js";
import { render } from "./render.js";

const LONGEST_SIDE = 4096;
const THUMB_SIDE = 108;
const STRIP_ROWS = 256;

const loaded = init();
let studio = null;

async function open(file) {
  const bitmap = await createImageBitmap(file);
  const scale = Math.min(1, LONGEST_SIDE / Math.max(bitmap.width, bitmap.height));
  const width = Math.max(1, Math.round(bitmap.width * scale));
  const height = Math.max(1, Math.round(bitmap.height * scale));
  const canvas = new OffscreenCanvas(width, height);
  const context = canvas.getContext("2d", { willReadFrequently: true });
  context.fillStyle = "#fff";
  context.fillRect(0, 0, width, height);
  context.drawImage(bitmap, 0, 0, width, height);
  bitmap.close();
  const side = Math.min(width, height);
  const thumb = await createImageBitmap(
    canvas,
    (width - side) / 2,
    (height - side) / 2,
    side,
    side,
    {
      resizeWidth: THUMB_SIDE,
      resizeHeight: THUMB_SIDE,
      resizeQuality: "high",
    },
  );
  const { data } = context.getImageData(0, 0, width, height);
  canvas.width = 0;
  studio?.free();
  studio = new Studio(width, height, new Uint8Array(data.buffer));
  return { bitmap: thumb };
}

async function make(request) {
  const { sheet, grid } = render(studio, request);
  const { width, height } = sheet;
  const canvas = new OffscreenCanvas(width, height);
  const context = canvas.getContext("2d", { willReadFrequently: true });
  for (let top = 0; top < height; top += STRIP_ROWS) {
    const pixels = new Uint8ClampedArray(sheet.rgba(top, STRIP_ROWS).buffer);
    context.putImageData(new ImageData(pixels, width), 0, top);
  }
  sheet.free();
  if (!request.full) return { bitmap: canvas.transferToImageBitmap(), grid };
  const blob = await canvas.convertToBlob();
  canvas.width = 0;
  return { blob, width, height };
}

async function answer({ id, file, request }) {
  try {
    await loaded;
    const result = file ? await open(file) : await make(request);
    self.postMessage({ id, result }, result?.bitmap ? [result.bitmap] : []);
  } catch (error) {
    self.postMessage({ id, error: String(error) });
  }
}

let queue = Promise.resolve();

self.onmessage = ({ data }) => {
  queue = queue.then(() => answer(data));
};
