import { describe, it, expect, vi, beforeEach, afterEach } from "vitest";
import { setupDOM } from "./fixture.js";

// ── Mock Worker ───────────────────────────────────────────────────────────────

class MockWorker {
  constructor() {
    this.onmessage = null;
    this._resolve = null;
  }

  postMessage(data) {
    // Queue the response for the next microtask so Promise chains settle.
    Promise.resolve().then(() => {
      if (this._resolve) {
        const fn = this._resolve;
        this._resolve = null;
        fn(data);
      }
    });
  }

  // Helper: next postMessage call will deliver `response` to onmessage.
  respondWith(response) {
    this._resolve = (sent) => {
      if (this.onmessage) {
        this.onmessage({ data: { id: sent.id, ...response } });
      }
    };
  }
}

let mockWorker;

// Import main.js after DOM is set up.
let main;

beforeEach(async () => {
  setupDOM();
  mockWorker = new MockWorker();
  vi.stubGlobal("Worker", vi.fn(() => mockWorker));
  // jsdom doesn't implement URL.createObjectURL/revokeObjectURL, and stubs
  // must preserve URL as a constructor (used by _ensureWorker's new URL(...)).
  class FakeURL {
    constructor(url) { this.href = String(url); }
    toString() { return this.href; }
    static createObjectURL = vi.fn(() => "blob:mock-url");
    static revokeObjectURL = vi.fn();
  }
  vi.stubGlobal("URL", FakeURL);
  main = await import("../main.js");
  main.setWorker(mockWorker);
});

afterEach(() => {
  vi.unstubAllGlobals();
  vi.resetModules();
});

// ── callWorker ────────────────────────────────────────────────────────────────

describe("callWorker", () => {
  it("resolves with result on success", async () => {
    const fakeResult = new Uint8Array([1, 2, 3]);
    mockWorker.respondWith({ result: fakeResult });
    const out = await main.callWorker("coloring", new Uint8Array([0]), {});
    expect(out).toBeInstanceOf(Uint8Array);
  });

  it("resolves with dims when worker sends dims", async () => {
    mockWorker.respondWith({ dims: [100, 80] });
    const out = await main.callWorker("dimensions", new Uint8Array([0]), {});
    expect(out).toEqual([100, 80]);
  });

  it("rejects on worker error", async () => {
    mockWorker.respondWith({ error: "DECODE_FAILED: bad image" });
    await expect(
      main.callWorker("coloring", new Uint8Array([0]), {})
    ).rejects.toMatch("DECODE_FAILED");
  });

  it("ignores messages with unknown id", () => {
    // Manually trigger onmessage with an unknown id — should not throw.
    expect(() => {
      mockWorker.onmessage({ data: { id: 9999, result: new Uint8Array() } });
    }).not.toThrow();
  });
});

// ── getParams ─────────────────────────────────────────────────────────────────

describe("getParams (coloring tab)", () => {
  it("reads coloring params from DOM", () => {
    const p = main.getParams();
    expect(p.blur_sigma).toBeCloseTo(1.4);
    expect(p.edge_low).toBeCloseTo(0.2);
    expect(p.edge_high).toBeCloseTo(0.6);
    expect(p.line_thickness).toBe(1);
    expect(p.invert).toBe(true);
  });
});

describe("getParams (puzzle tab)", () => {
  it("reads puzzle params from DOM when puzzle tab is active", async () => {
    // setupTabs registers the click listener that updates activeTab.
    main.setupTabs();
    document.querySelector('[data-tab="puzzle"].tab-btn').click();
    const p = main.getParams();
    expect(p.rows).toBe(4);
    expect(p.cols).toBe(6);
    expect(p.complexity).toBeCloseTo(0.35);
    expect(p.border_color_r).toBe(0x33);
  });
});

// ── i18n ──────────────────────────────────────────────────────────────────────

describe("i18n", () => {
  it("setLocale updates UI text to zh-TW", () => {
    main.setLocale("zh-TW");
    expect(document.documentElement.lang).toBe("zh-TW");
    expect(document.querySelector('[data-tab="coloring"]').textContent).toBe("著色頁");
    expect(document.getElementById("download-btn").textContent).toContain("下載 PNG");
  });

  it("sends readers to the support page in the language they are reading", () => {
    const link = document.querySelector("footer a");
    main.setLocale("en");
    expect(link.getAttribute("href")).toBe("https://linzeyan.github.io/support/");
    main.setLocale("zh-TW");
    expect(link.getAttribute("href")).toBe("https://linzeyan.github.io/zh-tw/support/");
  });

  it("localizes invalid-image error message", async () => {
    main.setLocale("zh-TW");
    await main.loadFile(null);
    expect(document.getElementById("error-msg").textContent).toContain("請拖曳圖片檔");
  });

  it("maps INVALID_PARAMS threshold order error", () => {
    main.showError("INVALID_PARAMS: Low threshold must be less than high threshold");
    expect(document.getElementById("error-msg").textContent).toContain("Low threshold");
  });

  it("maps INVALID_PARAMS blur range error", () => {
    main.showError("INVALID_PARAMS: blur_sigma must be between 0.5 and 5.0");
    expect(document.getElementById("error-msg").textContent).toContain("Blur must be between");
  });

  it("maps INVALID_PARAMS rows/cols range error", () => {
    main.showError("INVALID_PARAMS: rows/cols must be between 3 and 20");
    expect(document.getElementById("error-msg").textContent).toContain("Rows and columns");
  });

  it("maps INVALID_PARAMS complexity range error", () => {
    main.showError("INVALID_PARAMS: complexity must be between 0.0 and 1.0");
    expect(document.getElementById("error-msg").textContent).toContain("Complexity must be");
  });

  it("setupI18n handles localStorage getItem errors", () => {
    const spy = vi.spyOn(Storage.prototype, "getItem").mockImplementation(() => {
      throw new Error("blocked");
    });
    expect(() => main.setupI18n()).not.toThrow();
    spy.mockRestore();
  });

  it("setLocale handles localStorage setItem errors", () => {
    const spy = vi.spyOn(Storage.prototype, "setItem").mockImplementation(() => {
      throw new Error("blocked");
    });
    expect(() => main.setLocale("en")).not.toThrow();
    spy.mockRestore();
  });

  it("setupI18n wires language select change event", () => {
    main.setupI18n();
    const select = document.getElementById("lang-select");
    select.value = "zh-TW";
    select.dispatchEvent(new Event("change"));
    expect(document.documentElement.lang).toBe("zh-TW");
  });

  it("setLocale handles empty locale input", () => {
    main.setLocale();
    expect(document.documentElement.lang).toBe("en");
  });

  it("falls back to key text when translation key is missing", () => {
    const extra = document.createElement("span");
    extra.setAttribute("data-i18n", "missing.key");
    document.body.appendChild(extra);
    main.setLocale("en");
    expect(extra.textContent).toBe("missing.key");
  });

  it("localizes decode failed and image too small errors", () => {
    main.showError("DECODE_FAILED: invalid image");
    expect(document.getElementById("error-msg").textContent).toContain("Unable to decode image");
    main.showError("IMAGE_TOO_SMALL: too small");
    expect(document.getElementById("error-msg").textContent).toContain("Image is too small");
  });

  it("applyLocale tolerates empty i18n keys", () => {
    const plain = document.createElement("span");
    plain.setAttribute("data-i18n", "");
    const html = document.createElement("span");
    html.setAttribute("data-i18n-html", "");
    const img = document.createElement("img");
    img.setAttribute("data-i18n-alt", "");
    document.body.appendChild(plain);
    document.body.appendChild(html);
    document.body.appendChild(img);

    expect(() => main.setLocale("en")).not.toThrow();
  });

  it("setupI18n uses non-browser fallback when navigator is missing", async () => {
    vi.unstubAllGlobals();
    vi.resetModules();
    setupDOM();
    mockWorker = new MockWorker();
    vi.stubGlobal("Worker", vi.fn(() => mockWorker));
    class FakeURLNoNav {
      constructor(url) { this.href = String(url); }
      toString() { return this.href; }
      static createObjectURL = vi.fn(() => "blob:mock-url");
      static revokeObjectURL = vi.fn();
    }
    vi.stubGlobal("URL", FakeURLNoNav);
    vi.stubGlobal("navigator", undefined);
    const freshMain = await import("../main.js");
    expect(() => freshMain.setupI18n()).not.toThrow();
    expect(document.documentElement.lang).toBe("en");
  });

  it("setupI18n returns early when language select is missing", () => {
    document.getElementById("lang-select").remove();
    expect(() => main.setupI18n()).not.toThrow();
  });
});

// ── showError / clearError / showSpinner ─────────────────────────────────────

describe("showError", () => {
  it("sets error message text and makes visible", () => {
    main.showError("something went wrong");
    const el = document.getElementById("error-msg");
    expect(el.textContent).toBe("something went wrong");
    expect(el.hidden).toBe(false);
  });
});

describe("clearError", () => {
  it("hides the error message", () => {
    main.showError("oops");
    main.clearError();
    expect(document.getElementById("error-msg").hidden).toBe(true);
  });
});

describe("showSpinner", () => {
  it("shows spinner when true", () => {
    main.showSpinner(true);
    expect(document.getElementById("spinner").hidden).toBe(false);
  });

  it("hides spinner when false", () => {
    main.showSpinner(true);
    main.showSpinner(false);
    expect(document.getElementById("spinner").hidden).toBe(true);
  });
});

// ── process ───────────────────────────────────────────────────────────────────

describe("process", () => {
  it("does nothing when currentImageData is null", async () => {
    // currentImageData starts null after module reset
    await main.process();
    expect(document.getElementById("spinner").hidden).toBe(true);
  });

  it("calls callWorker and renders output on success", async () => {
    const fakeResult = new Uint8Array([137, 80, 78, 71]); // PNG magic bytes
    mockWorker.respondWith({ result: fakeResult });

    main.setImageData(new Uint8Array([0, 1, 2]));

    await main.process();

    expect(document.getElementById("output-img").hidden).toBe(false);
    expect(document.getElementById("download-btn").disabled).toBe(false);
  });

  it("shows error when worker rejects", async () => {
    mockWorker.respondWith({ error: "IMAGE_TOO_LARGE: ..." });
    main.setImageData(new Uint8Array([0]));

    await main.process();

    expect(document.getElementById("error-msg").hidden).toBe(false);
    expect(document.getElementById("error-msg").textContent).toContain("Image is too large");
  });

  it("revokes previous blob URL before creating new one", async () => {
    const fakeResult = new Uint8Array([1]);
    mockWorker.respondWith({ result: fakeResult });
    main.setImageData(new Uint8Array([0]));
    await main.process();

    // Second process call should revoke the previous blob
    mockWorker.respondWith({ result: fakeResult });
    await main.process();

    expect(URL.revokeObjectURL).toHaveBeenCalledTimes(1);
  });

  it("ignores stale success response from an older process call", async () => {
    const messages = [];
    const controlledWorker = {
      onmessage: null,
      postMessage: vi.fn((data) => messages.push(data)),
    };
    main.setWorker(controlledWorker);
    main.setImageData(new Uint8Array([0]));

    const first = main.process();
    const second = main.process();

    const firstId = messages[0].id;
    const secondId = messages[1].id;

    controlledWorker.onmessage({ data: { id: firstId, result: new Uint8Array([9]) } });
    controlledWorker.onmessage({ data: { id: secondId, result: new Uint8Array([1]) } });

    await Promise.all([first, second]);

    expect(URL.createObjectURL).toHaveBeenCalledTimes(1);
    expect(document.getElementById("error-msg").hidden).toBe(true);
  });

  it("ignores stale error response from an older process call", async () => {
    const messages = [];
    const controlledWorker = {
      onmessage: null,
      postMessage: vi.fn((data) => messages.push(data)),
    };
    main.setWorker(controlledWorker);
    main.setImageData(new Uint8Array([0]));

    const first = main.process();
    const second = main.process();

    const firstId = messages[0].id;
    const secondId = messages[1].id;

    controlledWorker.onmessage({ data: { id: firstId, error: "STALE_ERROR" } });
    controlledWorker.onmessage({ data: { id: secondId, result: new Uint8Array([1]) } });

    await Promise.all([first, second]);

    expect(document.getElementById("error-msg").hidden).toBe(true);
  });
});

// ── loadFile ──────────────────────────────────────────────────────────────────

describe("loadFile", () => {
  it("shows error for non-image file", async () => {
    const file = new File(["hello"], "test.txt", { type: "text/plain" });
    await main.loadFile(file);
    expect(document.getElementById("error-msg").hidden).toBe(false);
  });

  it("shows error when file is null", async () => {
    await main.loadFile(null);
    expect(document.getElementById("error-msg").hidden).toBe(false);
  });

  it("loads image file and reveals params section", async () => {
    const bytes = new Uint8Array([0, 1, 2, 3]);
    const file = new File([bytes], "test.png", { type: "image/png" });

    // FileReader is available in jsdom but readAsDataURL is async.
    // We need to let the event loop settle.
    mockWorker.respondWith({ result: new Uint8Array([1]) });

    await main.loadFile(file);

    expect(main.currentImageData).toBeTruthy();
    expect(document.getElementById("params-section").hidden).toBe(false);
  });
});

// ── setupDropZone ─────────────────────────────────────────────────────────────

describe("setupDropZone", () => {
  beforeEach(() => {
    main.setupDropZone();
  });

  it("adds drag-over class on dragover", () => {
    const zone = document.getElementById("drop-zone");
    zone.dispatchEvent(new Event("dragover", { bubbles: true }));
    expect(zone.classList.contains("drag-over")).toBe(true);
  });

  it("removes drag-over class on dragleave", () => {
    const zone = document.getElementById("drop-zone");
    zone.classList.add("drag-over");
    zone.dispatchEvent(new Event("dragleave"));
    expect(zone.classList.contains("drag-over")).toBe(false);
  });

  it("triggers file input click on zone click", () => {
    const fileInput = document.getElementById("file-input");
    const clickSpy = vi.spyOn(fileInput, "click");
    document.getElementById("drop-zone").click();
    expect(clickSpy).toHaveBeenCalled();
  });

  it("shows error for non-image on file-input change", () => {
    const input = document.getElementById("file-input");
    const file = new File(["x"], "a.txt", { type: "text/plain" });
    Object.defineProperty(input, "files", { value: [file] });
    input.dispatchEvent(new Event("change"));
    expect(document.getElementById("error-msg").hidden).toBe(false);
  });

  it("handles paste event with image", async () => {
    const file = new File(["x"], "pasted.png", { type: "image/png" });
    mockWorker.respondWith({ result: new Uint8Array([1]) });
    const pasteEvent = new Event("paste");
    pasteEvent.clipboardData = {
      items: [{ type: "image/png", getAsFile: () => file }],
    };
    document.dispatchEvent(pasteEvent);
    // loadFile runs async; just verify it was triggered (no error for valid image)
    await new Promise((r) => setTimeout(r, 0));
    expect(document.getElementById("error-msg").hidden).toBe(true);
  });

  it("ignores paste event with no image", () => {
    const pasteEvent = new Event("paste");
    pasteEvent.clipboardData = {
      items: [{ type: "text/plain", getAsFile: () => null }],
    };
    document.dispatchEvent(pasteEvent);
    // No error shown — nothing happened
    expect(document.getElementById("error-msg").hidden).toBe(true);
  });

  it("handles paste event with null clipboardData", () => {
    const pasteEvent = new Event("paste");
    pasteEvent.clipboardData = null;
    expect(() => document.dispatchEvent(pasteEvent)).not.toThrow();
  });

  it("calls loadFile on drop with non-image shows error", () => {
    const file = new File(["x"], "drop.txt", { type: "text/plain" });
    const dropEvent = new Event("drop", { bubbles: true });
    dropEvent.dataTransfer = { files: [file] };
    Object.defineProperty(dropEvent, "preventDefault", { value: vi.fn() });
    document.getElementById("drop-zone").dispatchEvent(dropEvent);
    expect(document.getElementById("error-msg").hidden).toBe(false);
  });
});

// ── setupTabs ─────────────────────────────────────────────────────────────────

describe("setupTabs", () => {
  beforeEach(() => {
    main.setupTabs();
  });

  it("switches activeTab on tab button click", () => {
    document.querySelector('[data-tab="puzzle"].tab-btn').click();
    expect(main.activeTab).toBe("puzzle");
  });

  it("adds active class to clicked tab", () => {
    const puzzleBtn = document.querySelector('[data-tab="puzzle"].tab-btn');
    puzzleBtn.click();
    expect(puzzleBtn.classList.contains("active")).toBe(true);
  });

  it("removes active class from previous tab", () => {
    const coloringBtn = document.querySelector('[data-tab="coloring"].tab-btn');
    document.querySelector('[data-tab="puzzle"].tab-btn').click();
    expect(coloringBtn.classList.contains("active")).toBe(false);
  });

  it("shows the correct tab panel", () => {
    document.querySelector('[data-tab="puzzle"].tab-btn').click();
    const coloringPanel = document.querySelector('.tab-panel[data-tab="coloring"]');
    const puzzlePanel = document.querySelector('.tab-panel[data-tab="puzzle"]');
    expect(coloringPanel.hidden).toBe(true);
    expect(puzzlePanel.hidden).toBe(false);
  });
});

// ── setupControls ─────────────────────────────────────────────────────────────

describe("setupControls", () => {
  beforeEach(() => {
    main.setupControls();
  });

  it("updates value label when range input changes", () => {
    const input = document.getElementById("blur_sigma");
    const label = document.getElementById("blur_sigma-val");
    input.value = "2.5";
    input.dispatchEvent(new Event("input"));
    expect(label.textContent).toBe("2.5");
  });

  it("handles range input with no corresponding label gracefully", () => {
    const input = document.getElementById("rows");
    expect(() => input.dispatchEvent(new Event("input"))).not.toThrow();
  });

  it("sets line_thickness on thickness button click", () => {
    document.querySelector('.thickness-btn[data-val="2"]').click();
    expect(document.getElementById("line_thickness").value).toBe("2");
  });

  it("marks clicked thickness button as active", () => {
    const btn = document.querySelector('.thickness-btn[data-val="2"]');
    btn.click();
    expect(btn.classList.contains("active")).toBe(true);
  });

  it("deactivates previous thickness button", () => {
    const prev = document.querySelector('.thickness-btn.active');
    document.querySelector('.thickness-btn[data-val="2"]').click();
    expect(prev.classList.contains("active")).toBe(false);
  });

  it("schedules a timer on invert change", () => {
    vi.useFakeTimers();
    document.getElementById("invert").dispatchEvent(new Event("change"));
    expect(vi.getTimerCount()).toBeGreaterThan(0);
    vi.useRealTimers();
  });

  it("schedules a timer on border_color change", () => {
    vi.useFakeTimers();
    document.getElementById("border_color").dispatchEvent(new Event("input"));
    expect(vi.getTimerCount()).toBeGreaterThan(0);
    vi.useRealTimers();
  });

  it("download button click does not throw when no blob", () => {
    const btn = document.getElementById("download-btn");
    btn.disabled = false;
    expect(() => btn.click()).not.toThrow();
  });
});

// ── scheduleProcess ───────────────────────────────────────────────────────────

describe("scheduleProcess", () => {
  it("does not run process immediately", () => {
    vi.useFakeTimers();
    // process() with null imageData is a no-op. Verify spinner stays hidden
    // (process would show it if it actually ran with imageData set).
    main.scheduleProcess();
    expect(document.getElementById("spinner").hidden).toBe(true);
    vi.useRealTimers();
  });

  it("runs process after debounce delay", () => {
    vi.useFakeTimers();
    main.scheduleProcess();
    // Timer is pending; spinner still hidden
    expect(document.getElementById("spinner").hidden).toBe(true);
    // Advance past debounce — process() fires (currentImageData is null → no-op)
    expect(() => vi.advanceTimersByTime(300)).not.toThrow();
    vi.useRealTimers();
  });

  it("debounces rapid calls — only one timer fires", () => {
    vi.useFakeTimers();
    main.scheduleProcess();
    main.scheduleProcess();
    main.scheduleProcess();
    // All three schedule, but only the last timer should be pending
    expect(vi.getTimerCount()).toBe(1);
    vi.useRealTimers();
  });
});

// ── _ensureWorker (lazy creation) ─────────────────────────────────────────────

describe("_ensureWorker lazy Worker creation", () => {
  it("creates Worker lazily on first callWorker call", async () => {
    // Reset modules so we get a fresh main.js with _worker = null.
    vi.resetModules();
    setupDOM();

    let createdWorker;
    const WorkerCtor = vi.fn(() => {
      createdWorker = new MockWorker();
      createdWorker.respondWith({ dims: [50, 40] });
      return createdWorker;
    });
    vi.stubGlobal("Worker", WorkerCtor);

    const freshMain = await import("../main.js");
    // Deliberately do NOT call setWorker — let callWorker trigger _ensureWorker.
    await freshMain.callWorker("dimensions", new Uint8Array([0]), {});

    expect(WorkerCtor).toHaveBeenCalledTimes(1);
    vi.unstubAllGlobals();
  });
});

// ── download button with blob ─────────────────────────────────────────────────

describe("download button (blob set)", () => {
  beforeEach(() => {
    main.setupControls();
  });

  it("triggers anchor download when blob is available", async () => {
    // Run process() to produce a blob.
    mockWorker.respondWith({ result: new Uint8Array([1, 2, 3]) });
    main.setImageData(new Uint8Array([0]));
    await main.process();

    // Now currentBlob is set; clicking download should create an anchor.
    const clickSpy = vi.fn();
    const origCreate = document.createElement.bind(document);
    vi.spyOn(document, "createElement").mockImplementation((tag) => {
      const el = origCreate(tag);
      if (tag === "a") vi.spyOn(el, "click").mockImplementation(clickSpy);
      return el;
    });

    document.getElementById("download-btn").click();
    expect(clickSpy).toHaveBeenCalled();
    document.createElement.mockRestore();
  });
});

// ── initApp ───────────────────────────────────────────────────────────────────

describe("initApp", () => {
  it("registers all event listeners without throwing", () => {
    expect(() => main.initApp()).not.toThrow();
  });

  it("sets up tab switching via initApp", () => {
    main.initApp();
    document.querySelector('[data-tab="puzzle"].tab-btn').click();
    expect(main.activeTab).toBe("puzzle");
  });
});
