# Pintu - Image Processing Web App Spec

## Overview

Pintu is a client-side web application that performs image processing entirely in the browser via WebAssembly. No server required. Two features:

1. **Coloring Page Generator** — Convert a photo into black-and-white line art suitable for coloring.
2. **Puzzle Effect Generator** — Overlay a jigsaw puzzle pattern onto a photo, producing a static puzzle-style image.

---

## Tech Stack

| Layer | Choice | Rationale |
|-------|--------|-----------|
| Image processing | Rust → WASM (`wasm-bindgen`) | Performance, memory safety, mature WASM toolchain |
| Build toolchain | `wasm-pack` | Standard Rust-to-WASM pipeline |
| Frontend | Vanilla HTML/CSS/JS | No framework overhead; the UI is simple enough |
| Bundler | `vite` + `vite-plugin-wasm` | Fast dev server, native WASM support |
| Image I/O | Browser `Canvas` API ↔ WASM `Vec<u8>` | Zero-copy via shared memory where possible |

---

## Architecture

```
┌─────────────────────────────────────────────────┐
│  Browser                                        │
│                                                 │
│  ┌───────────┐    postMessage     ┌───────────┐ │
│  │  Main      │ ◀═══════════════▶ │  Web      │ │
│  │  Thread    │   Uint8Array      │  Worker   │ │
│  │  (UI + JS) │  (transferable)   │  (WASM)   │ │
│  └─────┬─────┘                    └─────┬─────┘ │
│        │                                │       │
│        ▼                                ▼       │
│  ┌──────────┐                    ┌───────────┐  │
│  │  Canvas   │                    │  Rust     │  │
│  │  (render) │                    │  image    │  │
│  │           │                    │  crate    │  │
│  └──────────┘                    └───────────┘  │
└─────────────────────────────────────────────────┘
```

### Data Flow (Detailed)

```
User selects file
      │
      ▼
JS: FileReader.readAsArrayBuffer()
      │
      ▼
JS: new Uint8Array(buffer)
      │
      ▼
JS → Worker: postMessage({ cmd, imageData, params }, [buffer])
      │                                          ↑ transferable
      ▼
Worker: calls WASM exported function
      │
      ▼
WASM (Rust):
  1. image::load_from_memory(bytes) → DynamicImage
  2. Process (coloring / puzzle pipeline)
  3. Encode result → PNG bytes (Vec<u8>)
  4. Return Vec<u8> to JS via wasm-bindgen
      │
      ▼
Worker → Main: postMessage({ result: Uint8Array }, [buffer])
      │
      ▼
JS: URL.createObjectURL(new Blob([result], { type: "image/png" }))
      │
      ▼
Render to <img> or <canvas> + enable download button
```

### WASM Memory Model

- WASM has a single linear memory (default initial: 256 pages = 16 MB).
- `wasm-bindgen` handles `Vec<u8>` ↔ `Uint8Array` conversion by copying across the boundary.
- For a 4000×3000 RGBA image: 4000 × 3000 × 4 = ~46 MB. With intermediate buffers (grayscale, gradients, output), peak usage ~150 MB.
- WASM memory auto-grows. Maximum set to 1 GB (16384 pages) to prevent runaway allocation.

---

## WASM API Surface

All exported functions live in `pintu_core`. JS interacts only through these entry points.

### `generate_coloring_page`

```rust
#[wasm_bindgen]
pub fn generate_coloring_page(
    image_data: &[u8],       // Raw file bytes (PNG/JPEG/WebP)
    blur_sigma: f32,         // Gaussian blur σ
    edge_low: f32,           // Canny lower threshold (0.0 - 1.0, mapped to 0-255 internally)
    edge_high: f32,          // Canny upper threshold (0.0 - 1.0)
    line_thickness: u8,      // Dilation passes (0-3)
    invert: bool,            // true = black lines on white (default)
) -> Result<Vec<u8>, JsValue>  // PNG-encoded output bytes, or error string
```

**Error cases:**
- Invalid/corrupt image data → `Err("Failed to decode image: {format_error}")`
- Image too large (> 8192px on any side) → `Err("Image exceeds maximum dimension of 8192px")`
- `edge_low >= edge_high` → `Err("Low threshold must be less than high threshold")`

### `generate_puzzle_effect`

```rust
#[wasm_bindgen]
pub fn generate_puzzle_effect(
    image_data: &[u8],       // Raw file bytes
    rows: u8,                // Grid rows (3-20)
    cols: u8,                // Grid columns (3-20)
    tab_size: f32,           // Tab radius relative to edge length (0.15-0.45)
    border_width: f32,       // Border stroke width in pixels (0.5-5.0)
    border_color_r: u8,      // Border color RGB
    border_color_g: u8,
    border_color_b: u8,
    shadow_strength: f32,    // 3D shading intensity (0.0-1.0)
    jitter: f32,             // Grid randomization (0.0-0.15)
    seed: u32,               // RNG seed for reproducible tab directions + jitter
) -> Result<Vec<u8>, JsValue>  // PNG-encoded output bytes
```

**Error cases:**
- Invalid image data → same as above
- `rows` or `cols` out of range → `Err("rows/cols must be between 3 and 20")`
- Image too small for requested grid (piece < 20px) → `Err("Image too small for {rows}x{cols} grid. Minimum piece size is 20px.")`

### `get_image_dimensions`

```rust
#[wasm_bindgen]
pub fn get_image_dimensions(image_data: &[u8]) -> Result<Vec<u32>, JsValue>
// Returns [width, height] — used by JS to set up canvas and validate grid size
```

---

## Feature 1: Coloring Page Generator

### Goal

Turn a photograph into clean black-and-white line art that looks like a coloring book page.

### Algorithm Pipeline

```
Input Image (any format supported by `image` crate)
  │
  ▼
① Decode → DynamicImage → RgbaImage
  │
  ▼
② Grayscale Conversion
  │   Formula: L = 0.299R + 0.587G + 0.114B  (ITU-R BT.601)
  │   Output: Vec<f32> normalized to [0.0, 1.0], dimensions W×H
  ▼
③ Gaussian Blur
  │   Separable 2-pass (horizontal + vertical)
  │   Kernel radius = ceil(3σ), kernel size = 2r+1
  │   Output: Vec<f32> W×H
  ▼
④ Canny Edge Detection (see detailed section below)
  │   Output: Vec<u8> W×H, values 0 (no edge) or 255 (edge)
  ▼
⑤ Invert (if `invert` = true)
  │   0→255, 255→0
  │   Result: black lines on white background
  ▼
⑥ Morphological Dilation (if `line_thickness` > 0)
  │   Square structuring element 3×3
  │   Repeat `line_thickness` times
  │   Purpose: thicken 1px edges for printability
  ▼
⑦ Encode to PNG (8-bit grayscale)
  │   Output: Vec<u8> (PNG file bytes)
  ▼
Return to JS
```

### Parameters (User-Configurable)

| Parameter | Type | Default | Range | UI Control | Description |
|-----------|------|---------|-------|------------|-------------|
| `blur_sigma` | f32 | 1.4 | 0.5 - 5.0 | Slider, step 0.1 | Gaussian blur strength. Higher = smoother, fewer fine details. |
| `edge_low` | f32 | 0.2 | 0.04 - 0.8 | Slider, step 0.01 | Canny lower threshold (normalized). Lower = more edges retained. |
| `edge_high` | f32 | 0.6 | 0.2 - 1.0 | Slider, step 0.01 | Canny upper threshold (normalized). Higher = only strong edges. |
| `line_thickness` | u8 | 1 | 0 - 3 | Discrete buttons (0/1/2/3) | Dilation passes. 0 = raw 1px edges. |
| `invert` | bool | true | — | Checkbox | Black-on-white (true) vs white-on-black (false). |

### Canny Edge Detection — Full Algorithm

#### Step 1: Sobel Gradient Computation

Convolve with 3×3 Sobel kernels:

```
        ┌-1  0  1┐          ┌-1 -2 -1┐
  Kx =  │-2  0  2│    Ky =  │ 0  0  0│
        └-1  0  1┘          │ 1  2  1│
                             └        ┘
```

For each pixel (x, y):
- `Gx = Σ Kx[i][j] × I[x+i][y+j]`
- `Gy = Σ Ky[i][j] × I[x+i][y+j]`

Edge pixels (border) are skipped (set to 0).

#### Step 2: Gradient Magnitude and Direction

```
magnitude = sqrt(Gx² + Gy²)
direction = atan2(Gy, Gx)
```

Quantize direction to 4 bins:
- **0°** (horizontal): -22.5° ≤ θ < 22.5° or 157.5° ≤ θ < 202.5°
- **45°** (diagonal ↗): 22.5° ≤ θ < 67.5° or 202.5° ≤ θ < 247.5°
- **90°** (vertical): 67.5° ≤ θ < 112.5° or 247.5° ≤ θ < 292.5°
- **135°** (diagonal ↘): 112.5° ≤ θ < 157.5° or 292.5° ≤ θ < 337.5°

Normalize magnitude to [0.0, 1.0] by dividing by the maximum value in the image.

#### Step 3: Non-Maximum Suppression (NMS)

For each pixel, compare its magnitude with its two neighbors along the gradient direction:
- Direction 0° → compare with (x-1, y) and (x+1, y)
- Direction 45° → compare with (x-1, y-1) and (x+1, y+1)
- Direction 90° → compare with (x, y-1) and (x, y+1)
- Direction 135° → compare with (x+1, y-1) and (x-1, y+1)

If the pixel is not a local maximum, suppress it (set to 0). This thins edges to 1px width.

#### Step 4: Double Threshold + Hysteresis

Classify each surviving pixel:
- **Strong**: magnitude ≥ `edge_high` → definitely an edge
- **Weak**: `edge_low` ≤ magnitude < `edge_high` → edge only if connected to a strong pixel
- **Suppressed**: magnitude < `edge_low` → not an edge

Hysteresis via BFS/flood-fill:
1. Initialize output: all strong pixels = 255.
2. For each strong pixel, BFS to 8-connected neighbors. If neighbor is weak, promote to 255 and continue BFS from there.
3. All remaining weak pixels → 0.

**Complexity**: O(W × H) per step. Total 4 passes over the image.

### Gaussian Blur — Implementation

Separable convolution (two 1D passes instead of one 2D pass):

```
Kernel 1D: G(x) = (1/√(2πσ²)) × exp(-x²/(2σ²))
Radius r = ceil(3σ)
Kernel size = 2r + 1
Normalize kernel so Σ = 1.0
```

Pass 1: Convolve each row horizontally.
Pass 2: Convolve each column vertically.

**Boundary handling**: Clamp (repeat edge pixel). No wrap-around.

**Complexity**: O(W × H × r) per pass, vs O(W × H × r²) for non-separable.

### Morphological Dilation

For each pass:
```
out[x][y] = max(in[x+dx][y+dy]) for dx,dy ∈ {-1, 0, 1}
```
3×3 square structuring element. Boundary: treat out-of-bounds as 0.

### Output Format

- **PNG**: 8-bit grayscale. No alpha channel. Same dimensions as input.
- File size estimate: coloring page PNG compresses well (mostly white). A 2000×1500 coloring page ≈ 50-200 KB.

---

## Feature 2: Puzzle Effect Generator

### Goal

Overlay a jigsaw puzzle grid onto a photo, producing an image that looks like a completed jigsaw puzzle.

### Algorithm Pipeline

```
Input Image
  │
  ▼
① Decode → RgbaImage (W × H)
  │
  ▼
② Compute Grid Geometry
  │   piece_w = W / cols, piece_h = H / rows
  │   Apply jitter to internal grid lines
  │   For each internal edge, assign tab direction (RNG with seed)
  │
  ▼
③ Generate Edge Paths
  │   For each internal edge, compute Bezier control points for tab/blank
  │   For border edges, straight lines
  │
  ▼
④ Rasterize Piece Borders
  │   Draw each edge path onto a border mask (anti-aliased)
  │   Line width = `border_width`
  │   Color = `border_color`
  │
  ▼
⑤ Generate Shadow/Highlight Map
  │   For each piece:
  │     - Light source at top-left (315°)
  │     - Offset the piece mask by (1px, 1px) for highlight
  │     - Offset by (-1px, -1px) for shadow
  │     - Blur the shadow/highlight maps (small σ = 1.5)
  │
  ▼
⑥ Composite
  │   output = original_image
  │   output += shadow_map × shadow_strength (darken)
  │   output += highlight_map × shadow_strength (lighten)
  │   output = alpha_blend(output, border_mask)
  │
  ▼
⑦ Encode to PNG (RGBA)
```

### Grid Parameters

| Parameter | Type | Default | Range | UI Control | Description |
|-----------|------|---------|-------|------------|-------------|
| `cols` | u8 | 6 | 3 - 20 | Slider, step 1 | Number of columns. |
| `rows` | u8 | 4 | 3 - 20 | Slider, step 1 | Number of rows. |
| `tab_size` | f32 | 0.3 | 0.15 - 0.45 | Slider, step 0.01 | Tab radius relative to edge length. |
| `border_width` | f32 | 2.0 | 0.5 - 5.0 | Slider, step 0.5 | Border stroke width in pixels. |
| `border_color` | RGB | #333333 | any | Color picker | Color of piece borders. |
| `shadow_strength` | f32 | 0.3 | 0.0 - 1.0 | Slider, step 0.05 | Intensity of per-piece 3D shading. 0 = flat. |
| `jitter` | f32 | 0.0 | 0.0 - 0.15 | Slider, step 0.01 | Random offset of grid intersections (relative to piece size). |
| `seed` | u32 | random | 0 - 2³² | Hidden, auto-generated | RNG seed. Exposed for reproducibility. |

### Puzzle Edge Geometry — Bezier Tab Construction

Each edge connects two grid intersection points P0 and P1. The tab is a bump at the midpoint, constructed from cubic Bezier curves.

#### Coordinate System

For a horizontal edge from P0=(x0, y0) to P1=(x1, y0):
- Edge length: `L = x1 - x0`
- Tab height: `h = L × tab_size`
- Tab direction: `d = +1` (tab goes down) or `-1` (tab goes up), assigned by RNG

#### Control Points

The edge is split into 5 segments:

```
P0 ──── A ── B ─╮     ╭─ C ── D ──── P1
                 │     │
                 E ─── F
```

Defined as fractions of edge length L, with perpendicular offset h:

| Point | Position along edge | Perpendicular offset |
|-------|--------------------|--------------------|
| P0 | 0.0 | 0 |
| A | 0.35 × L | 0 |
| B | 0.35 × L | d × h × 0.3 |
| E | 0.40 × L | d × h |
| F | 0.60 × L | d × h |
| C | 0.65 × L | d × h × 0.3 |
| D | 0.65 × L | 0 |
| P1 | 1.0 | 0 |

Three cubic Bezier curves:
1. **Neck entry**: P0 → A (line), then cubic Bezier from A to E with control points B and (0.35L, d×h)
2. **Tab body**: Cubic Bezier from E to F with control points (0.35L, d×h×1.2) and (0.65L, d×h×1.2) — the bulge
3. **Neck exit**: Cubic Bezier from F to D with control points (0.65L, d×h) and C, then D → P1 (line)

For vertical edges, swap x/y axes.

#### Adjacent Piece Complementarity

If edge (row=2, col=3, direction=horizontal) has tab going **down** (d=+1), then the adjacent piece (row=3, col=3) sees it as a **blank** going **up** (d=-1). The same Bezier path is shared — it's just the border of two pieces.

#### Jitter

When `jitter > 0`, each internal grid intersection (xi, yj) is displaced:
```
xi' = xi + random(-jitter, +jitter) × piece_w
yj' = yj + random(-jitter, +jitter) × piece_h
```
Border intersections (edges of image) are never displaced.
RNG: simple xorshift32 seeded by `seed`, deterministic.

### Border Rasterization

Each Bezier curve is flattened to line segments using recursive subdivision:
- Subdivide until segment is shorter than 0.5px (adaptive tolerance).
- Draw each segment as an anti-aliased thick line using Xiaolin Wu's algorithm, extended for arbitrary width.

Alternatively (simpler): rasterize at 1px, then dilate by `ceil(border_width / 2)` passes and alpha-blend. This is less precise but much simpler.

**Chosen approach**: Flatten Bezier to polyline, then draw each segment with Bresenham + perpendicular thickness. Anti-alias the border edges. This balances quality and simplicity.

### 3D Shading Effect

For each puzzle piece:

1. **Build piece mask**: A binary mask of all pixels belonging to this piece (bounded by its 4 edges). Use scanline fill with the Bezier edge paths as boundaries.

2. **Shadow layer** (darker, offset bottom-right):
   - Erode the piece mask by 2px → `inner_mask`
   - Shift `inner_mask` by (-1, -1) → `shifted`
   - `shadow_region = inner_mask AND NOT shifted` (bottom-right inner border)
   - Gaussian blur with σ=1.5
   - Multiply by `shadow_strength`
   - Apply as darkening: `pixel.rgb = pixel.rgb × (1.0 - shadow_value × 0.4)`

3. **Highlight layer** (lighter, offset top-left):
   - Shift `inner_mask` by (+1, +1) → `shifted`
   - `highlight_region = inner_mask AND NOT shifted` (top-left inner border)
   - Gaussian blur with σ=1.5
   - Multiply by `shadow_strength`
   - Apply as lightening: `pixel.rgb = min(255, pixel.rgb + highlight_value × 60)`

The constants (0.4 darkening factor, 60 lightening addend) are tuned for subtle effect. When `shadow_strength = 0`, this step is skipped entirely.

### Output

- PNG, RGBA, same dimensions as input.
- The alpha channel is fully opaque (255) everywhere.

---

## Project Structure

```
pintu/
├── Cargo.toml                  # Workspace root
├── crates/
│   └── pintu-core/
│       ├── Cargo.toml
│       └── src/
│           ├── lib.rs          # wasm_bindgen entry points (3 exported functions)
│           ├── coloring.rs     # Coloring page pipeline (orchestrator)
│           ├── puzzle.rs       # Puzzle effect pipeline (orchestrator)
│           ├── edge.rs         # Canny edge detection (Sobel, NMS, hysteresis)
│           ├── blur.rs         # Separable Gaussian blur
│           ├── morphology.rs   # Dilation for line thickening
│           ├── bezier.rs       # Cubic Bezier generation + flattening
│           ├── rasterize.rs    # Line drawing, anti-aliasing, scanline fill
│           └── utils.rs        # Grayscale conversion, image decode/encode helpers
├── web/
│   ├── index.html
│   ├── style.css
│   ├── main.js                 # UI logic, tab switching, slider wiring
│   ├── worker.js               # Web Worker: loads WASM, processes messages
│   ├── vite.config.js
│   └── package.json
├── tests/
│   ├── coloring_test.rs        # Unit tests for edge detection, blur
│   └── puzzle_test.rs          # Unit tests for grid geometry, Bezier
├── docs/
│   └── spec.md                 # This file
└── README.md
```

### Module Responsibilities

| Module | Responsibility | Public API |
|--------|---------------|------------|
| `lib.rs` | WASM bindings, parameter validation, decode/encode | 3 exported functions |
| `coloring.rs` | Orchestrate: grayscale → blur → canny → invert → dilate | `fn process(image: &GrayImage, params: &ColoringParams) -> GrayImage` |
| `puzzle.rs` | Orchestrate: grid → edges → rasterize → shade → composite | `fn process(image: &RgbaImage, params: &PuzzleParams) -> RgbaImage` |
| `edge.rs` | Canny implementation | `fn canny(image: &[f32], w: u32, h: u32, low: f32, high: f32) -> Vec<u8>` |
| `blur.rs` | Gaussian blur | `fn gaussian_blur(image: &[f32], w: u32, h: u32, sigma: f32) -> Vec<f32>` |
| `morphology.rs` | Binary dilation | `fn dilate(image: &[u8], w: u32, h: u32, passes: u8) -> Vec<u8>` |
| `bezier.rs` | Puzzle edge paths | `fn generate_edge_path(p0, p1, tab_dir, tab_size) -> Vec<Point>` |
| `rasterize.rs` | Draw paths onto image | `fn draw_polyline(image: &mut RgbaImage, points: &[Point], width: f32, color: Rgba)` |
| `utils.rs` | Grayscale, decode, encode | Helper functions |

---

## UI Design

### Layout

```
┌─────────────────────────────────────────────────────────┐
│  🎨 Pintu                           [Coloring] [Puzzle] │  ← tab bar
├──────────────────────┬──────────────────────────────────┤
│                      │                                  │
│   Input Preview      │      Output Preview              │
│   (thumbnail)        │      (processed result)          │
│                      │                                  │
│   ┌──────────────┐   │      ┌──────────────────────┐    │
│   │              │   │      │                      │    │
│   │   drag &     │   │      │                      │    │
│   │   drop here  │   │      │      (canvas)        │    │
│   │              │   │      │                      │    │
│   └──────────────┘   │      └──────────────────────┘    │
│                      │                                  │
│   [Choose File]      │      [⬇ Download PNG]            │
│                      │                                  │
├──────────────────────┴──────────────────────────────────┤
│  Parameters                                             │
│                                                         │
│  Blur      ●━━━━━━━━━━━━━━━━○  1.4                     │
│  Detail    ●━━━━━━━━━━━━○━━━━  0.2 / 0.6               │
│  Thickness [0] [●1] [2] [3]                             │
│                                                         │
│            [Processing... ████░░ ]  ← shown during WASM │
└─────────────────────────────────────────────────────────┘
```

### Interaction Flow

1. **Page load**: Empty state. Drop zone prominent. Parameters section collapsed/grayed out.

2. **Image loaded**:
   - Input preview shows thumbnail (max 400px wide, CSS scaled).
   - Parameters section activates.
   - Auto-trigger first processing with default parameters.

3. **Parameter change**:
   - Debounce 300ms from last change.
   - Show "Processing..." indicator.
   - Post message to Web Worker with current params.
   - On result: render to output canvas, hide indicator.

4. **Download**:
   - Click button → trigger `<a download="pintu-coloring.png" href="{blob_url}">`.
   - Filename: `pintu-coloring-{timestamp}.png` or `pintu-puzzle-{timestamp}.png`.

5. **Tab switch**:
   - Preserve loaded image across tabs.
   - Each tab maintains its own parameter state.
   - Re-process with new tab's pipeline on switch.

6. **Error state**:
   - If WASM returns error, show inline message below output area (red text).
   - Examples: "Image too large", "Invalid parameters".

### Responsive Behavior

- **Desktop (≥ 768px)**: Side-by-side layout (input left, output right).
- **Mobile (< 768px)**: Stacked layout (input top, output below, params at bottom).
- Parameters always below the images for easy thumb access on mobile.

### Drag-and-Drop

- Drop zone accepts: `image/png`, `image/jpeg`, `image/webp`, `image/bmp`.
- Visual feedback: dashed border turns solid + background color change on dragover.
- Multiple files: ignore all but the first.
- Paste from clipboard: also supported (listen for `paste` event on `document`).

---

## Key Dependencies (Rust)

| Crate | Version | Purpose |
|-------|---------|---------|
| `image` | latest | Decode/encode PNG, JPEG, WebP, BMP. Pixel buffer types. |
| `wasm-bindgen` | latest | Rust ↔ JS FFI. |
| `js-sys` | latest | Access JS types (Uint8Array). |
| `getrandom` | latest, feature `js` | RNG seeding in WASM environment. |

**No** external image processing crates (no `imageproc`, no `opencv`). All algorithms implemented from scratch to minimize WASM binary size.

Target WASM binary size: < 500 KB (gzipped) with `wasm-opt -Oz`.

---

## Error Handling

### WASM → JS Errors

All WASM functions return `Result<Vec<u8>, JsValue>`. Error string format:

```
"[ErrorCode] Human-readable message"
```

Error codes:

| Code | Meaning |
|------|---------|
| `DECODE_FAILED` | Image bytes could not be decoded |
| `IMAGE_TOO_LARGE` | Exceeds 8192px dimension limit |
| `INVALID_PARAMS` | Parameter value out of valid range |
| `IMAGE_TOO_SMALL` | Image too small for requested puzzle grid |
| `PROCESSING_FAILED` | Unexpected error during processing |

### JS Error Handling

```js
worker.onmessage = (e) => {
  if (e.data.error) {
    showError(e.data.error);  // Display inline, red text
    return;
  }
  renderResult(e.data.result);
};
```

### Input Validation

- **JS side** (fast feedback): Check file type, file size (< 50 MB), basic sanity.
- **WASM side** (authoritative): Validate all parameters, check decoded image dimensions.

---

## Performance Considerations

### Image Size Limits

| Scenario | Limit | Behavior |
|----------|-------|----------|
| Input dimension | 8192px max per side | Error if exceeded |
| Preview processing | Resize to 1024px longest side | Fast preview during slider adjustment |
| Final output | Original resolution | Triggered by "Download" or auto after 1s idle |

### Preview vs. Full Resolution

While the user adjusts sliders, process at **preview resolution** (1024px max). This keeps interaction latency under 200ms for most images. When parameters stabilize (no change for 1000ms), auto-process at full resolution in background.

### Web Worker

- WASM runs in a dedicated Web Worker → UI thread stays responsive.
- Single worker instance, reused across operations.
- If a new request arrives while processing, set a flag; on completion, check flag and re-process with latest params (debounce in worker).

### Memory

- Reuse allocated buffers between frames when dimensions haven't changed.
- Drop intermediate buffers eagerly (Rust ownership handles this naturally).

---

## Testing Strategy

### Rust Unit Tests

| Test | What it verifies |
|------|------------------|
| `test_grayscale` | Correct luminance formula applied |
| `test_gaussian_blur_identity` | Blur with σ→0 returns near-original |
| `test_gaussian_blur_uniform` | Blur of uniform image returns same image |
| `test_sobel_horizontal_edge` | Known horizontal gradient produces correct Gx/Gy |
| `test_sobel_vertical_edge` | Known vertical gradient |
| `test_canny_simple_box` | White box on black background → 4 edges detected |
| `test_canny_thresholds` | Higher threshold → fewer edges |
| `test_nms_thins_edges` | Edges are exactly 1px wide after NMS |
| `test_dilation` | Single pixel dilates to 3×3 after 1 pass |
| `test_bezier_endpoints` | Flattened curve starts at P0, ends at P1 |
| `test_bezier_symmetry` | Tab and blank are mirror images |
| `test_grid_complementarity` | Adjacent edges have opposite tab directions |
| `test_grid_jitter_bounds` | Jitter never pushes intersections outside image |
| `test_puzzle_deterministic` | Same seed → same output |

### Integration Tests

| Test | What it verifies |
|------|------------------|
| `test_coloring_roundtrip` | Load test PNG → process → output is valid PNG with correct dimensions |
| `test_puzzle_roundtrip` | Load test PNG → process → output is valid PNG with correct dimensions |
| `test_coloring_all_white` | All-white input → all-white output (no edges) |
| `test_coloring_all_black` | All-black input → all-white output (no edges) |
| `test_puzzle_minimum_grid` | 3×3 grid on smallest valid image succeeds |

### Manual / Visual Tests

- Compare coloring page output against reference images (manual review).
- Verify puzzle border alignment at piece boundaries.
- Test with real photos: portraits, landscapes, text, high-contrast.

---

## Acceptance Criteria

### Feature 1: Coloring Page

- [ ] User can load a JPEG/PNG/WebP image.
- [ ] Output is a clean black-and-white line drawing (no gray, no color artifacts).
- [ ] Adjusting `blur_sigma` visibly changes the level of detail.
- [ ] Adjusting thresholds visibly changes which edges appear.
- [ ] `line_thickness = 0` produces thin (1px) lines; `= 3` produces visibly thicker lines.
- [ ] Output PNG can be downloaded and printed at input resolution.
- [ ] Processing a 2000×1500 image completes in < 2 seconds on modern hardware.

### Feature 2: Puzzle Effect

- [ ] Output looks like a completed jigsaw puzzle with interlocking pieces.
- [ ] Each piece has visible tab/blank connections to neighbors.
- [ ] Border edges (image boundary) are straight — no tabs protrude outside.
- [ ] Shadow effect gives a subtle 3D appearance at default settings.
- [ ] Changing `rows`/`cols` re-divides the image correctly.
- [ ] `jitter > 0` produces an organic, non-uniform grid.
- [ ] Same `seed` always produces the same puzzle layout.
- [ ] Processing a 2000×1500 image completes in < 3 seconds on modern hardware.

### General

- [ ] App works offline after initial load (all processing is client-side).
- [ ] WASM binary < 500 KB gzipped.
- [ ] No UI freeze during processing (Web Worker).
- [ ] Drag-and-drop works.
- [ ] Clipboard paste works.
- [ ] Responsive layout: usable on mobile (≥ 375px width).
- [ ] Download filename includes feature name and timestamp.

---

## Non-Goals (Out of Scope)

- Server-side processing.
- User accounts or cloud storage.
- Batch processing of multiple images.
- Interactive jigsaw puzzle game (dragging pieces).
- Mobile-native app.
- SVG output for coloring pages (stretch goal, not in v1).
- Undo/redo of parameter changes.

---

## Implementation Order

| Phase | Scope | Deliverable | Verify |
|-------|-------|-------------|--------|
| 1 | Project scaffolding | Rust workspace + wasm-pack + Vite. Load image in JS, pass to WASM, return unchanged PNG, render to canvas. | Image round-trip works. |
| 2 | Coloring page core | Grayscale, Gaussian blur, Canny edge detection, invert, dilation. | Unit tests pass. Manual visual check on test images. |
| 3 | Puzzle effect core | Grid geometry, Bezier tab generation, border rasterization, 3D shading, compositing. | Unit tests pass. Visual check on test images. |
| 4 | UI | Tabs, sliders, drag-and-drop, live preview (debounced), download button, responsive layout. | All acceptance criteria met. |
| 5 | Optimization | Web Worker, preview/full-res split, wasm-opt, performance tuning. | Processing time targets met. WASM size target met. |
