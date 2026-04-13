import init, {
  generate_coloring_page,
  generate_puzzle_effect,
  get_image_dimensions,
} from "./pkg/pintu_core.js";

let ready = false;

async function ensureInit() {
  if (!ready) {
    await init();
    ready = true;
  }
}

// Exported for testing — allows injecting a mock WASM module.
export async function handleMessage({ cmd, imageData, params }, postFn) {
  await ensureInit();

  if (cmd === "coloring") {
    const result = generate_coloring_page(
      imageData,
      params.blur_sigma,
      params.edge_low,
      params.edge_high,
      params.line_thickness,
      params.invert,
    );
    postFn({ result }, [result.buffer]);
  } else if (cmd === "puzzle") {
    const result = generate_puzzle_effect(
      imageData,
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
      params.seed,
    );
    postFn({ result }, [result.buffer]);
  } else if (cmd === "dimensions") {
    const dims = get_image_dimensions(imageData);
    postFn({ dims: Array.from(dims) });
  } else {
    throw new Error(`Unknown command: ${cmd}`);
  }
}

// Wire up the worker message handler in the actual Worker environment.
// In tests, `self` is the jsdom window, not a DedicatedWorkerGlobalScope,
// so this block still executes but postMessage goes to the mocked self.
self.onmessage = async (e) => {
  const { id, cmd, imageData, params } = e.data;
  try {
    await handleMessage({ cmd, imageData, params }, (data, transfer) => {
      self.postMessage({ id, ...data }, transfer ?? []);
    });
  } catch (err) {
    self.postMessage({ id, error: err.toString() }, []);
  }
};
