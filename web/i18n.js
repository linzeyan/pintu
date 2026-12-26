const TEXT = {
  en: {
    title: "Pintu: photos to colouring pages and puzzles",
    language: "Language",
    sponsor: "Sponsor",
    "sponsor.url": "https://linzeyan.github.io/support/",
    "welcome.title": "Turn a photo into a colouring page or a puzzle",
    "welcome.privacy":
      "Drop a photo here, paste one, or choose a file.\nIt never leaves your device.",
    mode: "What to make",
    "mode.coloring": "Colouring page",
    "mode.puzzle": "Puzzle",
    "coloring.detail": "Detail",
    "coloring.detail.0": "Simple",
    "coloring.detail.1": "Medium",
    "coloring.detail.2": "Fine",
    line: "Lines",
    "line.0": "Thin",
    "line.1": "Medium",
    "line.2": "Thick",
    "puzzle.pieces": "Pieces",
    "puzzle.count": "{count} ({cols} × {rows})",
    "puzzle.shape": "Shapes",
    "puzzle.shape.0": "Regular",
    "puzzle.shape.1": "Natural",
    "puzzle.shape.2": "Wild",
    "puzzle.depth": "Relief",
    "puzzle.depth.0": "Flat",
    "puzzle.depth.1": "Soft",
    "puzzle.depth.2": "Deep",
    "puzzle.color": "Line colour",
    "puzzle.shuffle": "Cut again",
    "photo.pick": "Choose a photo",
    "photo.change": "New photo",
    "action.print": "Print",
    "action.download": "Download",
    "status.busy": "Working…",
    "error.open": "This browser cannot open that file. Try a JPEG or PNG photo.",
    "error.make": "The picture could not be made. Try a smaller photo.",
  },
  "zh-TW": {
    title: "Pintu：照片變著色頁、變拼圖",
    language: "語言",
    sponsor: "贊助開發",
    "sponsor.url": "https://linzeyan.github.io/zh-tw/support/",
    "welcome.title": "把照片變成著色頁或拼圖",
    "welcome.privacy": "把照片拖進來、貼上，或選一個檔案。\n照片只在你的裝置上處理。",
    mode: "要做什麼",
    "mode.coloring": "著色頁",
    "mode.puzzle": "拼圖",
    "coloring.detail": "細節",
    "coloring.detail.0": "簡單",
    "coloring.detail.1": "適中",
    "coloring.detail.2": "精細",
    line: "線條",
    "line.0": "細",
    "line.1": "中",
    "line.2": "粗",
    "puzzle.pieces": "片數",
    "puzzle.count": "{count} 片（{cols} × {rows}）",
    "puzzle.shape": "形狀",
    "puzzle.shape.0": "整齊",
    "puzzle.shape.1": "自然",
    "puzzle.shape.2": "奔放",
    "puzzle.depth": "立體感",
    "puzzle.depth.0": "平面",
    "puzzle.depth.1": "微凸",
    "puzzle.depth.2": "厚實",
    "puzzle.color": "線條顏色",
    "puzzle.shuffle": "換個切法",
    "photo.pick": "選一張照片",
    "photo.change": "換照片",
    "action.print": "列印",
    "action.download": "下載 PNG",
    "status.busy": "處理中…",
    "error.open": "這個瀏覽器打不開這個檔案。請改用 JPEG 或 PNG 照片。",
    "error.make": "圖片沒有做出來。請改用小一點的照片。",
  },
};

const STORAGE_KEY = "pintu.locale";

function savedLocale() {
  try {
    return localStorage.getItem(STORAGE_KEY);
  } catch {
    return null;
  }
}

export function detectLocale() {
  const saved = savedLocale();
  if (saved in TEXT) return saved;
  return navigator.language.toLowerCase().startsWith("zh") ? "zh-TW" : "en";
}

export function rememberLocale(locale) {
  try {
    localStorage.setItem(STORAGE_KEY, locale);
  } catch {
    return;
  }
}

export function translator(locale) {
  return (key, values = {}) =>
    TEXT[locale][key].replace(/\{(\w+)\}/g, (_, name) => String(values[name]));
}

export const keysOf = (locale) => Object.keys(TEXT[locale]).sort();
