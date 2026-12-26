import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { startApp } from "../app.js";
import { keysOf } from "../i18n.js";
import html from "../index.html?raw";

const $ = (selector) => document.querySelector(selector);
const tick = () => new Promise((resolve) => setTimeout(resolve));

let worker;
let drawn;
let onDocument;

class FakeWorker {
  sent = [];

  postMessage(message) {
    this.sent.push(message);
  }

  async answer(reply = {}) {
    const { id, request } = this.sent.shift();
    const picture = { bitmap: { width: 16, height: 9 }, grid: { cols: 8, rows: 6, count: 48 } };
    const file = { blob: new Blob(["png"]), width: 3508, height: 2480 };
    const thumb = { bitmap: { width: 108, height: 108 } };
    const result = request ? (request.full ? file : picture) : thumb;
    this.onmessage({ data: { id, result, ...reply } });
    await tick();
    return request;
  }
}

function choose(name) {
  const input = $("#file");
  Object.defineProperty(input, "files", {
    value: [new File(["x"], name)],
    configurable: true,
  });
  input.dispatchEvent(new Event("change", { bubbles: true }));
}

async function openPhoto(name = "cow.jpg") {
  choose(name);
  await worker.answer();
  await worker.answer();
}

async function pick(selector) {
  $(selector).click();
  await tick();
}

function transfer(type, key, files) {
  const event = new Event(type, { bubbles: true, cancelable: true });
  event[key] = { files };
  return event;
}

beforeEach(() => {
  document.documentElement.innerHTML = html;
  onDocument = vi.spyOn(document, "addEventListener");
  localStorage.clear();
  vi.spyOn(navigator, "language", "get").mockReturnValue("en-GB");
  drawn = [];
  HTMLCanvasElement.prototype.getContext = function getContext() {
    return { transferFromImageBitmap: () => drawn.push(this.id) };
  };
  URL.createObjectURL = vi.fn(() => "blob:picture");
  URL.revokeObjectURL = vi.fn();
  HTMLImageElement.prototype.decode = () => Promise.resolve();
  window.print = vi.fn();
  worker = new FakeWorker();
  startApp(worker);
});

afterEach(() => {
  for (const listener of onDocument.mock.calls) document.removeEventListener(...listener);
  vi.restoreAllMocks();
});

describe("a browser that keeps nothing", () => {
  it("fb20261226b: still works, and changes language for this visit", async () => {
    document.documentElement.innerHTML = html;
    vi.spyOn(window, "localStorage", "get").mockImplementation(() => {
      throw new DOMException("denied", "SecurityError");
    });
    startApp(worker);
    expect($("#pick").textContent).toBe("Choose a photo");
    $("#language").value = "zh-TW";
    $("#language").dispatchEvent(new Event("change"));
    expect($("#pick").textContent).toBe("選一張照片");
  });
});

describe("opening a photo", () => {
  it("shows only the invitation until there is a photo", async () => {
    expect($("#welcome").hidden).toBe(false);
    expect($("#tray").hidden).toBe(true);
    await openPhoto();
    expect($("#welcome").hidden).toBe(true);
    expect($("#tray").hidden).toBe(false);
    expect($("#page-coloring").hidden).toBe(false);
  });

  it("moves the keyboard on to the options when the button it was on goes away", async () => {
    $("#pick").focus();
    await openPhoto();
    expect(document.activeElement.name).toBe("mode");
  });

  it("fb20261226a: shows a small copy of the photo, never the file a browser would decode whole", async () => {
    await openPhoto();
    expect($("#original").width).toBe(108);
    expect(drawn).toContain("original");
    expect(URL.createObjectURL).not.toHaveBeenCalled();
  });

  it("fb20261225f: can open the same file again", async () => {
    await openPhoto();
    expect($("#file").value).toBe("");
    choose("cow.jpg");
    expect(worker.sent[0].file.name).toBe("cow.jpg");
  });

  it("fb20261225g: takes a photo dropped anywhere instead of leaving the page", async () => {
    const over = transfer("dragover", "dataTransfer", []);
    $("header").dispatchEvent(over);
    expect(over.defaultPrevented).toBe(true);
    const drop = transfer("drop", "dataTransfer", [new File(["x"], "dropped.png")]);
    $("header").dispatchEvent(drop);
    expect(drop.defaultPrevented).toBe(true);
    expect(worker.sent[0].file.name).toBe("dropped.png");
  });

  it("takes a pasted photo", () => {
    document.dispatchEvent(transfer("paste", "clipboardData", [new File(["x"], "pasted.png")]));
    expect(worker.sent[0].file.name).toBe("pasted.png");
  });

  it("ignores a paste or a drop that holds no file", () => {
    document.dispatchEvent(transfer("paste", "clipboardData", []));
    document.dispatchEvent(transfer("drop", "dataTransfer", []));
    expect(worker.sent).toEqual([]);
    expect($("#welcome").hidden).toBe(false);
  });

  it("keeps showing where to drop until the photo is dragged off the page", () => {
    const leave = (relatedTarget) =>
      document.dispatchEvent(Object.assign(new Event("dragleave"), { relatedTarget }));
    document.dispatchEvent(transfer("dragover", "dataTransfer", []));
    leave($("header"));
    expect(document.body.classList.contains("dropping")).toBe(true);
    leave(null);
    expect(document.body.classList.contains("dropping")).toBe(false);
  });

  it("explains a file that cannot be opened and keeps the photo before it", async () => {
    await openPhoto();
    choose("notes.txt");
    await worker.answer({ error: "InvalidStateError" });
    expect($("#notice").hidden).toBe(false);
    expect($("#notice").textContent).toContain("JPEG or PNG");
    expect($("#page-coloring").hidden).toBe(false);
    expect($("#download").disabled).toBe(false);
  });

  it("never shows the old photo's picture as the new photo's", async () => {
    await openPhoto("first.jpg");
    choose("second.jpg");
    $("#coloring-options input[name=line][value='2']").click();
    await worker.answer();
    expect($("#page-coloring").hidden).toBe(true);
    drawn = [];
    await worker.answer();
    expect(drawn).toEqual([]);
    await worker.answer();
    expect(drawn).toEqual(["page-coloring"]);
  });
});

describe("changing options", () => {
  it("fb20261225h: skips the choices passed over while a picture is being made", async () => {
    await openPhoto();
    await pick("#coloring-options input[name=detail][value='0']");
    await pick("#coloring-options input[name=line][value='0']");
    await pick("#coloring-options input[name=line][value='2']");
    expect(worker.sent).toHaveLength(1);
    await worker.answer();
    expect(worker.sent).toHaveLength(1);
    const { options } = await worker.answer();
    expect(options).toEqual({ detail: 0, line: 2 });
    expect(worker.sent).toHaveLength(0);
    expect($("#table").getAttribute("aria-busy")).toBe("false");
  });

  it("fb20261225e: does not offer the colouring page as a puzzle", async () => {
    await openPhoto();
    await pick("#mode input[value=puzzle]");
    expect($("#page-coloring").hidden).toBe(true);
    expect($("#page-puzzle").hidden).toBe(true);
    expect($("#download").disabled).toBe(true);
    const { mode, options } = await worker.answer();
    expect(mode).toBe("puzzle");
    expect(options).toMatchObject({ pieces: 3, wobble: 0.04, depth: 0.5, line: 0 });
    expect(options.color).toBe("#262626");
    expect($("#pieces-count").textContent).toBe("48 (8 × 6)");
    expect($("#download").disabled).toBe(false);
  });

  it("cuts the same photo differently", async () => {
    await openPhoto();
    await pick("#mode input[value=puzzle]");
    const before = await worker.answer();
    await pick("#shuffle");
    const after = await worker.answer();
    expect(after.options).toEqual({ ...before.options, seed: expect.any(Number) });
    expect(after.options.seed).not.toBe(before.options.seed);
  });

  it("removes the outdated picture when a new one cannot be made", async () => {
    await openPhoto();
    await pick("#coloring-options input[name=detail][value='2']");
    await worker.answer({ error: "unreachable" });
    expect($("#page-coloring").hidden).toBe(true);
    expect($("#download").disabled).toBe(true);
    expect($("#notice").textContent).toContain("could not be made");
  });
});

describe("taking the picture away", () => {
  it("downloads the full size picture, named after the photo and the mode", async () => {
    await openPhoto("my.cow.jpg");
    const saved = [];
    HTMLAnchorElement.prototype.click = function click() {
      saved.push(this.download);
    };
    await pick("#download");
    expect($("#download").disabled).toBe(true);
    const request = await worker.answer();
    expect(request).toMatchObject({ mode: "coloring", full: true });
    expect(saved).toEqual(["my.cow-coloring.png"]);
    expect($("#download").disabled).toBe(false);
  });

  it("prints the full size picture with the paper turned to fit", async () => {
    await openPhoto();
    await pick("#print");
    expect((await worker.answer()).full).toBe(true);
    expect(window.print).toHaveBeenCalledOnce();
    expect($("#paper").textContent).toContain("landscape");
    expect($("#print-sheet").getAttribute("src")).toBe("blob:picture");
  });

  it("prints an upright picture on upright paper", async () => {
    await openPhoto();
    await pick("#print");
    await worker.answer({ result: { blob: new Blob(["png"]), width: 2480, height: 3508 } });
    expect($("#paper").textContent).toContain("portrait");
  });

  it("does not print a picture whose options were changed while it was made", async () => {
    await openPhoto();
    await pick("#print");
    await pick("#coloring-options input[name=line][value='2']");
    await worker.answer();
    expect(window.print).not.toHaveBeenCalled();
    expect($("#print-sheet").hasAttribute("src")).toBe(false);
  });

  it("forgets the printed picture once the options change", async () => {
    await openPhoto();
    await pick("#print");
    await worker.answer();
    await pick("#coloring-options input[name=line][value='2']");
    expect($("#print-sheet").hasAttribute("src")).toBe(false);
  });

  it("says so when the full size picture cannot be made", async () => {
    await openPhoto();
    for (const button of ["#download", "#print"]) {
      await pick(button);
      await worker.answer({ error: "out of memory" });
      expect($("#notice").hidden).toBe(false);
      expect($(button).disabled).toBe(false);
    }
    expect(window.print).not.toHaveBeenCalled();
  });
});

describe("language", () => {
  it("has every text in both languages, and every text the page asks for", () => {
    expect(keysOf("zh-TW")).toEqual(keysOf("en"));
    const asked = [...document.querySelectorAll("[data-i18n]")].map((e) => e.dataset.i18n);
    expect(keysOf("en")).toEqual(expect.arrayContaining(asked));
  });

  it("switches the whole page and remembers the choice", () => {
    expect($("#pick").textContent).toBe("Choose a photo");
    $("#language").value = "zh-TW";
    $("#language").dispatchEvent(new Event("change"));
    expect($("#pick").textContent).toBe("選一張照片");
    expect(document.documentElement.lang).toBe("zh-TW");
    expect($("header a").href).toContain("/zh-tw/support/");
    startApp(new FakeWorker());
    expect(document.documentElement.lang).toBe("zh-TW");
  });
});
