// ── Worker setup ─────────────────────────────────────────────────────────────

let _worker = null;
let _pendingCallbacks = new Map();
let _msgId = 0;

// Exported so tests can inject a mock worker.
export function setWorker(w) {
  _worker = w;
  _worker.onmessage = _handleWorkerMessage;
}

function _ensureWorker() {
  if (!_worker) {
    _worker = new Worker(new URL("./worker.js", import.meta.url), {
      type: "module",
    });
    _worker.onmessage = _handleWorkerMessage;
  }
  return _worker;
}

function _handleWorkerMessage(e) {
  const { id, result, error, dims } = e.data;
  const cb = _pendingCallbacks.get(id);
  if (!cb) return;
  _pendingCallbacks.delete(id);
  if (error) cb.reject(error);
  else cb.resolve(dims ?? result);
}

export function callWorker(cmd, imageData, params) {
  return new Promise((resolve, reject) => {
    const id = _msgId++;
    _pendingCallbacks.set(id, { resolve, reject });
    const copy = new Uint8Array(imageData);
    _ensureWorker().postMessage({ id, cmd, imageData: copy, params }, [copy.buffer]);
  });
}

// ── State ─────────────────────────────────────────────────────────────────────

export let currentImageData = null;
export function setImageData(data) { currentImageData = data; }
let currentBlob = null;
export let activeTab = "coloring";
let debounceTimer = null;
let processingCounter = 0;

export const defaultParams = {
  coloring: {
    blur_sigma: 1.4,
    edge_low: 0.2,
    edge_high: 0.6,
    line_thickness: 1,
    invert: true,
  },
  puzzle: {
    rows: 4,
    cols: 6,
    tab_size: 0.3,
    border_width: 2.0,
    border_color_r: 0x33,
    border_color_g: 0x33,
    border_color_b: 0x33,
    shadow_strength: 0.3,
    jitter: 0.0,
    seed: Math.floor(Math.random() * 0xffffffff),
  },
};

export function getParams() {
  if (activeTab === "coloring") {
    return {
      blur_sigma: parseFloat(document.getElementById("blur_sigma").value),
      edge_low: parseFloat(document.getElementById("edge_low").value),
      edge_high: parseFloat(document.getElementById("edge_high").value),
      line_thickness: parseInt(document.getElementById("line_thickness").value),
      invert: document.getElementById("invert").checked,
    };
  } else {
    const hex = document.getElementById("border_color").value;
    return {
      rows: parseInt(document.getElementById("rows").value),
      cols: parseInt(document.getElementById("cols").value),
      tab_size: parseFloat(document.getElementById("tab_size").value),
      border_width: parseFloat(document.getElementById("border_width").value),
      border_color_r: parseInt(hex.slice(1, 3), 16),
      border_color_g: parseInt(hex.slice(3, 5), 16),
      border_color_b: parseInt(hex.slice(5, 7), 16),
      shadow_strength: parseFloat(document.getElementById("shadow_strength").value),
      jitter: parseFloat(document.getElementById("jitter").value),
      seed: defaultParams.puzzle.seed,
    };
  }
}

// ── Processing ────────────────────────────────────────────────────────────────

export async function process() {
  if (!currentImageData) return;

  const requestId = ++processingCounter;
  showSpinner(true);
  clearError();

  try {
    const result = await callWorker(activeTab, currentImageData, getParams());

    if (requestId !== processingCounter) return;

    const blob = new Blob([result], { type: "image/png" });
    if (currentBlob) URL.revokeObjectURL(currentBlob);
    currentBlob = URL.createObjectURL(blob);

    const img = document.getElementById("output-img");
    img.src = currentBlob;
    img.hidden = false;

    document.getElementById("download-btn").disabled = false;
  } catch (err) {
    if (requestId !== processingCounter) return;
    showError(String(err));
  } finally {
    if (requestId === processingCounter) showSpinner(false);
  }
}

export function scheduleProcess() {
  clearTimeout(debounceTimer);
  debounceTimer = setTimeout(process, 300);
}

// ── Image loading ─────────────────────────────────────────────────────────────

export async function loadFile(file) {
  if (!file || !file.type.startsWith("image/")) {
    showError("Please drop an image file (PNG, JPEG, or WebP).");
    return;
  }

  const buf = await file.arrayBuffer();
  currentImageData = new Uint8Array(buf);

  const reader = new FileReader();
  reader.onload = (e) => {
    const preview = document.getElementById("input-img");
    preview.src = e.target.result;
    preview.hidden = false;
    document.getElementById("drop-label").hidden = true;
  };
  reader.readAsDataURL(file);

  document.getElementById("params-section").hidden = false;
  scheduleProcess();
}

// ── UI helpers ────────────────────────────────────────────────────────────────

export function showSpinner(on) {
  document.getElementById("spinner").hidden = !on;
}

export function showError(msg) {
  const el = document.getElementById("error-msg");
  el.textContent = msg;
  el.hidden = false;
}

export function clearError() {
  document.getElementById("error-msg").hidden = true;
}

// ── DOM wiring ────────────────────────────────────────────────────────────────

export function setupDropZone() {
  const zone = document.getElementById("drop-zone");

  zone.addEventListener("dragover", (e) => {
    e.preventDefault();
    zone.classList.add("drag-over");
  });
  zone.addEventListener("dragleave", () => zone.classList.remove("drag-over"));
  zone.addEventListener("drop", (e) => {
    e.preventDefault();
    zone.classList.remove("drag-over");
    loadFile(e.dataTransfer.files[0]);
  });
  zone.addEventListener("click", () => document.getElementById("file-input").click());

  document.getElementById("file-input").addEventListener("change", (e) => {
    loadFile(e.target.files[0]);
  });

  document.addEventListener("paste", (e) => {
    const item = [...(e.clipboardData?.items ?? [])].find((i) =>
      i.type.startsWith("image/")
    );
    if (item) loadFile(item.getAsFile());
  });
}

export function setupTabs() {
  document.querySelectorAll(".tab-btn").forEach((btn) => {
    btn.addEventListener("click", () => {
      activeTab = btn.dataset.tab;
      document.querySelectorAll(".tab-btn").forEach((b) => b.classList.remove("active"));
      btn.classList.add("active");
      document.querySelectorAll(".tab-panel").forEach((p) => {
        p.hidden = p.dataset.tab !== activeTab;
      });
      scheduleProcess();
    });
  });
}

export function setupControls() {
  document.querySelectorAll("input[type=range]").forEach((input) => {
    const label = document.getElementById(input.id + "-val");
    input.addEventListener("input", () => {
      if (label) label.textContent = input.value;
      scheduleProcess();
    });
  });

  document.querySelectorAll(".thickness-btn").forEach((btn) => {
    btn.addEventListener("click", () => {
      document.querySelectorAll(".thickness-btn").forEach((b) => b.classList.remove("active"));
      btn.classList.add("active");
      document.getElementById("line_thickness").value = btn.dataset.val;
      scheduleProcess();
    });
  });

  document.getElementById("invert").addEventListener("change", scheduleProcess);
  document.getElementById("border_color").addEventListener("input", scheduleProcess);

  document.getElementById("download-btn").addEventListener("click", () => {
    if (!currentBlob) return;
    const ts = new Date().toISOString().replace(/[:.]/g, "-").slice(0, 19);
    const a = document.createElement("a");
    a.href = currentBlob;
    a.download = `pintu-${activeTab}-${ts}.png`;
    a.click();
  });
}

// ── App entry point ───────────────────────────────────────────────────────────

export function initApp() {
  setupDropZone();
  setupTabs();
  setupControls();
}
