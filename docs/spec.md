# Pintu

Turns a photo into a colouring page or a jigsaw puzzle picture. Everything runs in the browser;
there is no backend.

## What a person does

1. Choose a photo with the button, drop it anywhere on the page, or paste it.
2. Pick what to make: a colouring page or a puzzle. The result is the page itself, and follows
   every change.
3. Adjust it.
4. Download a PNG or print it.

| Colouring page | Choices |
|---|---|
| Detail | simple, medium, fine: at most about 45, 110 or 220 areas |
| Lines | thin, medium, thick |

| Puzzle | Choices |
|---|---|
| Pieces | 6, 12, 24, 48, 80, 120, 200, 300 or 500, shown with the grid that is really cut |
| Shapes | regular, natural, wild: how far each knob strays from the middle and from its neighbours |
| Relief | flat, soft, deep |
| Lines | thin, medium, thick, in any colour |
| Cut again | same settings, other knobs |

## Rules

- A colouring page is black on white, and every outline is closed, so any area can be filled.
- Only thin dark shapes, such as the lines of a drawing or a black stripe, are filled in black.
- Line widths follow the size of the picture, so the preview looks like the download.
- A colouring page is saved 3508 px long, which is A4 at 300 dpi. A puzzle keeps the size of the
  photo.
- The grid is the one with near-square pieces that comes closest to the number asked for.
- The photo stands the way its EXIF data says. Transparent parts become white. A photo longer than
  4096 px is made smaller first.
- A picture on screen always belongs to the current photo and mode. While the next one is being
  made the previous settings stay visible; if it cannot be made, it is taken away.
- A file the browser cannot decode is refused with a message, and the photo before it stays.
- Printing turns the paper to match the picture.
- The interface is in English and Traditional Chinese, and remembers the choice if the browser lets it.

## How it is built

- `crates/pintu-core`: `Studio` holds one photo and draws from it.
  - Colouring page: work at 900 px, smooth the photo while keeping its edges, split it into flat
    patches, merge neighbours in order of how little the picture loses, then trace the borders
    between the areas that are left and ease them into curves. The areas for each detail level are
    kept, so changing the line width does not repeat the work.
  - Puzzle: one line of knobs per row and column, a bevel lit from the top left, then the line.
- `web/worker.js`: decodes the photo, runs the core, and answers in the order it was asked.
- `web/app.js`: the page. While a picture is being made, further changes only mark that another is
  wanted, and the next one uses the latest settings.
- `web/render.js`: turns the settings into calls to the core.
- `web/i18n.js`: the texts.

## Not included

- Removing the background or finding the subject; that needs a trained model.
- Decoding formats the browser does not know, such as HEIC outside Safari.
- A puzzle that can be played on screen, or cutting files for a machine.
