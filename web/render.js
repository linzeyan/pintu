export const PIECES = [6, 12, 24, 48, 80, 120, 200, 300, 500];

const PREVIEW_SIDE = 1600;
const A4_SIDE_AT_300_DPI = 3508;

export function render(studio, { mode, options, full }) {
  if (mode === "coloring") {
    const side = full ? A4_SIDE_AT_300_DPI : PREVIEW_SIDE;
    return { picture: studio.coloring(options.detail, options.line, side) };
  }
  const { pieces, wobble, depth, line, color, seed } = options;
  const [cols, rows] = studio.grid(PIECES[pieces]);
  const ink = parseInt(color.slice(1), 16);
  return {
    picture: studio.puzzle(PIECES[pieces], wobble, depth, line, ink, seed, full),
    grid: { cols, rows, count: cols * rows },
  };
}
