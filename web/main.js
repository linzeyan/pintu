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

// ── i18n ──────────────────────────────────────────────────────────────────────

const LOCALE_STORAGE_KEY = "pintu.locale";
const TRANSLATIONS = {
  en: {
    "lang.label": "Language",
    "tab.coloring": "Coloring Page",
    "tab.puzzle": "Puzzle Effect",
    "drop.label": "Drop an image here<br/>or click to choose",
    "img.inputAlt": "Input preview",
    "img.outputAlt": "Output",
    "action.download": "⬇ Download PNG",
    "footer.sponsor": "Sponsor",
    "footer.sponsorUrl": "https://linzeyan.github.io/support/",
    "coloring.blur": "Blur",
    "coloring.blurHint": "(detail level)",
    "coloring.edgeLow": "Edge low threshold",
    "coloring.edgeHigh": "Edge high threshold",
    "coloring.lineThickness": "Line thickness",
    "coloring.invert": "Black lines on white background",
    "puzzle.rows": "Rows",
    "puzzle.cols": "Columns",
    "puzzle.tabSize": "Tab size",
    "puzzle.complexity": "Complexity",
    "puzzle.borderWidth": "Border width (px)",
    "puzzle.borderColor": "Border color",
    "puzzle.shadow": "Shadow strength",
    "puzzle.jitter": "Jitter",
    "error.invalidImageFile": "Please drop an image file (PNG, JPEG, or WebP).",
    "error.decodeFailed": "Unable to decode image. Please try another file.",
    "error.imageTooLarge": "Image is too large (maximum size is 8192px per side).",
    "error.imageTooSmall": "Image is too small for the current puzzle grid.",
    "error.lowHighOrder": "Low threshold must be less than high threshold.",
    "error.blurRange": "Blur must be between 0.5 and 5.0.",
    "error.gridRange": "Rows and columns must be between 3 and 20.",
    "error.complexityRange": "Complexity must be between 0.0 and 1.0.",
  },
  "zh-TW": {
    "lang.label": "語言",
    "tab.coloring": "著色頁",
    "tab.puzzle": "拼圖效果",
    "drop.label": "將圖片拖曳到這裡<br/>或點擊選擇",
    "img.inputAlt": "輸入預覽",
    "img.outputAlt": "輸出結果",
    "action.download": "⬇ 下載 PNG",
    "footer.sponsor": "贊助開發",
    "footer.sponsorUrl": "https://linzeyan.github.io/zh-tw/support/",
    "coloring.blur": "模糊",
    "coloring.blurHint": "（細節層級）",
    "coloring.edgeLow": "邊緣低閾值",
    "coloring.edgeHigh": "邊緣高閾值",
    "coloring.lineThickness": "線條粗細",
    "coloring.invert": "白底黑線",
    "puzzle.rows": "列數",
    "puzzle.cols": "欄數",
    "puzzle.tabSize": "卡榫大小",
    "puzzle.complexity": "複雜度",
    "puzzle.borderWidth": "邊框寬度（像素）",
    "puzzle.borderColor": "邊框顏色",
    "puzzle.shadow": "陰影強度",
    "puzzle.jitter": "抖動",
    "error.invalidImageFile": "請拖曳圖片檔（PNG、JPEG 或 WebP）。",
    "error.decodeFailed": "圖片解碼失敗，請嘗試其他檔案。",
    "error.imageTooLarge": "圖片太大（單邊上限 8192 像素）。",
    "error.imageTooSmall": "圖片對目前拼圖網格來說太小。",
    "error.lowHighOrder": "低閾值必須小於高閾值。",
    "error.blurRange": "模糊參數必須介於 0.5 到 5.0。",
    "error.gridRange": "列數與欄數必須介於 3 到 20。",
    "error.complexityRange": "複雜度必須介於 0.0 到 1.0。",
  },
};

export let currentLocale = "en";

function normalizeLocale(locale) {
  if (!locale) return "en";
  if (locale.toLowerCase().startsWith("zh")) return "zh-TW";
  return locale === "en" ? "en" : "en";
}

function getStoredLocale() {
  try {
    return localStorage.getItem(LOCALE_STORAGE_KEY);
  } catch {
    return null;
  }
}

function setStoredLocale(locale) {
  try {
    localStorage.setItem(LOCALE_STORAGE_KEY, locale);
  } catch {
    // no-op
  }
}

function tr(key) {
  return TRANSLATIONS[currentLocale]?.[key] ?? TRANSLATIONS.en[key] ?? key;
}

function localizeError(msg) {
  const raw = String(msg);
  if (raw.startsWith("DECODE_FAILED:")) return tr("error.decodeFailed");
  if (raw.startsWith("IMAGE_TOO_LARGE:")) return tr("error.imageTooLarge");
  if (raw.startsWith("IMAGE_TOO_SMALL:")) return tr("error.imageTooSmall");
  if (raw.startsWith("INVALID_PARAMS: Low threshold must be less than high threshold")) {
    return tr("error.lowHighOrder");
  }
  if (raw.startsWith("INVALID_PARAMS: blur_sigma must be between 0.5 and 5.0")) {
    return tr("error.blurRange");
  }
  if (raw.startsWith("INVALID_PARAMS: rows/cols must be between 3 and 20")) {
    return tr("error.gridRange");
  }
  if (raw.startsWith("INVALID_PARAMS: complexity must be between 0.0 and 1.0")) {
    return tr("error.complexityRange");
  }
  return raw;
}

function applyLocale(locale) {
  currentLocale = normalizeLocale(locale);
  document.documentElement.lang = currentLocale;

  document.querySelectorAll("[data-i18n]").forEach((el) => {
    const key = el.dataset.i18n;
    if (!key) return;
    el.textContent = tr(key);
  });

  document.querySelectorAll("[data-i18n-html]").forEach((el) => {
    const key = el.dataset.i18nHtml;
    if (!key) return;
    el.innerHTML = tr(key);
  });

  document.querySelectorAll("[data-i18n-alt]").forEach((el) => {
    const key = el.dataset.i18nAlt;
    if (!key) return;
    el.setAttribute("alt", tr(key));
  });

  document.querySelectorAll("[data-i18n-href]").forEach((el) => {
    el.setAttribute("href", tr(el.dataset.i18nHref));
  });

  const select = document.getElementById("lang-select");
  if (select && select.value !== currentLocale) {
    select.value = currentLocale;
  }
}

export function setLocale(locale) {
  applyLocale(locale);
  setStoredLocale(currentLocale);
}

export function setupI18n() {
  const select = document.getElementById("lang-select");
  const browserLocale = typeof navigator !== "undefined" ? navigator.language : "en";
  const initialLocale = normalizeLocale(getStoredLocale() ?? browserLocale);

  applyLocale(initialLocale);

  if (!select) return;
  select.addEventListener("change", () => {
    setLocale(select.value);
  });
}

// ── State ─────────────────────────────────────────────────────────────────────

export let currentImageData = null;
export function setImageData(data) {
  currentImageData = data;
}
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
    complexity: 0.35,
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
      complexity: parseFloat(document.getElementById("complexity").value),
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
    showError(tr("error.invalidImageFile"));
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
  el.textContent = localizeError(msg);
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
    const item = [...(e.clipboardData?.items ?? [])].find((i) => i.type.startsWith("image/"));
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
  setupI18n();
  setupDropZone();
  setupTabs();
  setupControls();
}
