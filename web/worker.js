import init, { Studio } from "./pkg/pintu_core.js";
import { render } from "./render.js";

const LONGEST_SIDE = 4096;

const loaded = init();
let studio = null;

async function open(file) {
  const bitmap = await createImageBitmap(file);
  const scale = Math.min(1, LONGEST_SIDE / Math.max(bitmap.width, bitmap.height));
  const width = Math.max(1, Math.round(bitmap.width * scale));
  const height = Math.max(1, Math.round(bitmap.height * scale));
  const context = new OffscreenCanvas(width, height).getContext("2d");
  context.fillStyle = "#fff";
  context.fillRect(0, 0, width, height);
  context.drawImage(bitmap, 0, 0, width, height);
  bitmap.close();
  const { data } = context.getImageData(0, 0, width, height);
  studio?.free();
  studio = new Studio(width, height, new Uint8Array(data.buffer));
}

async function make(request) {
  const { picture, grid } = render(studio, request);
  const { width, height } = picture;
  const canvas = new OffscreenCanvas(width, height);
  const pixels = new Uint8ClampedArray(picture.into_rgba().buffer);
  canvas.getContext("2d").putImageData(new ImageData(pixels, width, height), 0, 0);
  return request.full
    ? { blob: await canvas.convertToBlob(), width, height }
    : { bitmap: canvas.transferToImageBitmap(), grid };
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
