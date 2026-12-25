import { detectLocale, rememberLocale, translator } from "./i18n.js";

const $ = (selector) => document.querySelector(selector);

function connect(worker) {
  const waiting = new Map();
  let next = 0;
  worker.onmessage = ({ data: { id, result, error } }) => {
    const { resolve, reject } = waiting.get(id);
    waiting.delete(id);
    if (error) reject(new Error(error));
    else resolve(result);
  };
  return (message) =>
    new Promise((resolve, reject) => {
      next += 1;
      waiting.set(next, { resolve, reject });
      worker.postMessage({ ...message, id: next });
    });
}

export function startApp(worker) {
  const ask = connect(worker);
  const pages = { coloring: $("#page-coloring"), puzzle: $("#page-puzzle") };
  let locale = detectLocale();
  let t = translator(locale);
  let mode = "coloring";
  let photo = null;
  let grid = null;
  let notice = null;
  let seed = Math.floor(Math.random() * 2 ** 32);
  let wanted = 0;
  let opening = 0;
  let drawing = false;
  let saving = false;

  const readOptions = () => {
    const { color, ...numbers } = Object.fromEntries(new FormData($(`#${mode}-options`)));
    const options = Object.fromEntries(
      Object.entries(numbers).map(([name, value]) => [name, Number(value)]),
    );
    return mode === "puzzle" ? { ...options, color, seed } : options;
  };

  const arrange = () => {
    const busy = opening > 0 || drawing || saving;
    document.body.dataset.mode = mode;
    $("#welcome").hidden = Boolean(photo);
    $("#tray").hidden = !photo;
    for (const [name, page] of Object.entries(pages)) {
      page.hidden = name !== mode || !page.dataset.ready;
      $(`#${name}-options`).hidden = name !== mode;
    }
    for (const button of [$("#print"), $("#download")]) {
      button.disabled = opening > 0 || saving || !pages[mode].dataset.ready;
    }
    $("#busy").hidden = !busy;
    $("#table").setAttribute("aria-busy", String(busy));
    $("#notice").hidden = !notice;
    $("#notice").textContent = notice ? t(notice) : "";
    $("#pieces-count").textContent = grid ? t("puzzle.count", grid) : "";
    if (grid) $("#pieces").setAttribute("aria-valuetext", t("puzzle.count", grid));
  };

  const say = (key) => {
    notice = key;
    arrange();
  };

  const speak = () => {
    t = translator(locale);
    document.documentElement.lang = locale;
    document.title = t("title");
    document
      .querySelectorAll("[data-i18n]")
      .forEach((element) => (element.textContent = t(element.dataset.i18n)));
    $("#language").value = locale;
    $("#language").setAttribute("aria-label", t("language"));
    $("#mode").setAttribute("aria-label", t("mode"));
    for (const [name, page] of Object.entries(pages)) {
      page.setAttribute("aria-label", t(`mode.${name}`));
    }
    $("header a").textContent = t("sponsor");
    $("header a").href = t("sponsor.url");
    arrange();
  };

  const show = (page, { bitmap, grid: cut }) => {
    page.width = bitmap.width;
    page.height = bitmap.height;
    page.getContext("bitmaprenderer").transferFromImageBitmap(bitmap);
    page.dataset.ready = "true";
    if (cut) grid = cut;
  };

  const refresh = async () => {
    wanted += 1;
    $("#print-sheet").removeAttribute("src");
    if (!photo || drawing) return;
    drawing = true;
    notice = null;
    arrange();
    let made;
    do {
      made = wanted;
      const source = photo;
      const page = pages[mode];
      try {
        const result = await ask({ request: { mode, options: readOptions(), full: false } });
        if (source === photo) show(page, result);
        notice = null;
      } catch {
        delete page.dataset.ready;
        notice = "error.make";
      }
      arrange();
    } while (made !== wanted);
    drawing = false;
    arrange();
  };

  const openPhoto = async (file) => {
    opening += 1;
    say(null);
    let failed = false;
    try {
      await ask({ file });
    } catch {
      failed = true;
    }
    opening -= 1;
    if (failed) {
      say("error.open");
      return;
    }
    const first = !photo;
    if (photo) URL.revokeObjectURL(photo.url);
    photo = { name: file.name.replace(/\.[^.]*$/, ""), url: URL.createObjectURL(file) };
    $("#original").src = photo.url;
    for (const page of Object.values(pages)) delete page.dataset.ready;
    grid = null;
    arrange();
    if (first) $("#mode input:checked").focus();
    await refresh();
  };

  const makeFull = async () => {
    saving = true;
    say(null);
    let result = null;
    try {
      result = await ask({ request: { mode, options: readOptions(), full: true } });
    } catch {
      notice = "error.make";
    }
    saving = false;
    arrange();
    return result;
  };

  const download = async () => {
    const name = `${photo.name}-${mode}.png`;
    const result = await makeFull();
    if (!result) return;
    const link = document.createElement("a");
    link.href = URL.createObjectURL(result.blob);
    link.download = name;
    link.click();
    setTimeout(() => URL.revokeObjectURL(link.href), 1000);
  };

  const print = async () => {
    const version = wanted;
    const result = await makeFull();
    if (!result || version !== wanted) return;
    const sheet = $("#print-sheet");
    const url = URL.createObjectURL(result.blob);
    sheet.src = url;
    await sheet.decode();
    URL.revokeObjectURL(url);
    const direction = result.width > result.height ? "landscape" : "portrait";
    $("#paper").textContent = `@page { size: ${direction}; margin: 10mm; }`;
    window.print();
  };

  const pick = () => $("#file").click();
  $("#pick").addEventListener("click", pick);
  $("#change").addEventListener("click", pick);
  $("#file").addEventListener("change", ({ target }) => {
    const [file] = target.files;
    target.value = "";
    if (file) openPhoto(file);
  });
  document.addEventListener("paste", ({ clipboardData }) => {
    const [file] = clipboardData.files;
    if (file) openPhoto(file);
  });
  document.addEventListener("dragover", (event) => {
    event.preventDefault();
    document.body.classList.add("dropping");
  });
  document.addEventListener("dragleave", ({ relatedTarget }) => {
    if (!relatedTarget) document.body.classList.remove("dropping");
  });
  document.addEventListener("drop", (event) => {
    event.preventDefault();
    document.body.classList.remove("dropping");
    const [file] = event.dataTransfer.files;
    if (file) openPhoto(file);
  });
  $("#mode").addEventListener("change", ({ target }) => {
    mode = target.value;
    arrange();
    refresh();
  });
  $("#coloring-options").addEventListener("input", refresh);
  $("#puzzle-options").addEventListener("input", refresh);
  $("#shuffle").addEventListener("click", () => {
    seed = (seed + 1) % 2 ** 32;
    refresh();
  });
  $("#download").addEventListener("click", download);
  $("#print").addEventListener("click", print);
  $("#language").addEventListener("change", ({ target }) => {
    locale = target.value;
    rememberLocale(locale);
    speak();
  });

  speak();
}
