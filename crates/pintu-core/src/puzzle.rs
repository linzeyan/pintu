use image::RgbaImage;

use crate::{
    bezier::{Point, generate_edge_path},
    rasterize::draw_polyline,
};

pub struct PuzzleParams {
    pub rows: u8,
    pub cols: u8,
    pub tab_size: f32,
    pub border_width: f32,
    pub border_color: [u8; 3],
    pub shadow_strength: f32,
    pub jitter: f32,
    pub seed: u32,
}

impl Default for PuzzleParams {
    fn default() -> Self {
        Self {
            rows: 4,
            cols: 6,
            tab_size: 0.3,
            border_width: 2.0,
            border_color: [0x33, 0x33, 0x33],
            shadow_strength: 0.3,
            jitter: 0.0,
            seed: 42,
        }
    }
}

pub fn process(image: &RgbaImage, params: &PuzzleParams) -> RgbaImage {
    let (w, h) = image.dimensions();
    let rows = params.rows as u32;
    let cols = params.cols as u32;

    let piece_w = w as f32 / cols as f32;
    let piece_h = h as f32 / rows as f32;

    // Build grid intersection points with optional jitter
    let intersections = build_intersections(
        rows,
        cols,
        w,
        h,
        piece_w,
        piece_h,
        params.jitter,
        params.seed,
    );

    // For each internal edge, assign tab direction (deterministic via RNG)
    let h_tabs = build_h_tabs(rows, cols, params.seed); // horizontal edges: (rows+1) × cols
    let v_tabs = build_v_tabs(rows, cols, params.seed); // vertical edges: rows × (cols+1)

    let mut output = image.clone();

    // Apply 3D shading per piece before drawing borders
    if params.shadow_strength > 0.0 {
        apply_shading(
            &mut output,
            &intersections,
            rows,
            cols,
            params.shadow_strength,
        );
    }

    // Draw all edges
    let border_color = [
        params.border_color[0],
        params.border_color[1],
        params.border_color[2],
        255u8,
    ];

    // Horizontal internal edges (between rows)
    for row in 1..rows {
        for col in 0..cols {
            let p0 = intersections[(row * (cols + 1) + col) as usize];
            let p1 = intersections[(row * (cols + 1) + col + 1) as usize];
            let tab_dir = h_tabs[((row - 1) * cols + col) as usize];
            let path = generate_edge_path(p0, p1, tab_dir, params.tab_size);
            draw_polyline(&mut output, &path, params.border_width, border_color);
        }
    }

    // Vertical internal edges (between cols)
    for row in 0..rows {
        for col in 1..cols {
            let p0 = intersections[(row * (cols + 1) + col) as usize];
            let p1 = intersections[((row + 1) * (cols + 1) + col) as usize];
            let tab_dir = v_tabs[(row * (cols - 1) + col - 1) as usize];
            let path = generate_edge_path(p0, p1, tab_dir, params.tab_size);
            draw_polyline(&mut output, &path, params.border_width, border_color);
        }
    }

    // Border edges (straight lines along image boundary)
    draw_border_edges(&mut output, w, h, params.border_width, border_color);

    output
}

/// Build a (rows+1) × (cols+1) grid of intersection points.
#[allow(clippy::too_many_arguments)]
fn build_intersections(
    rows: u32,
    cols: u32,
    img_w: u32,
    img_h: u32,
    piece_w: f32,
    piece_h: f32,
    jitter: f32,
    seed: u32,
) -> Vec<Point> {
    let count = ((rows + 1) * (cols + 1)) as usize;
    let mut pts = Vec::with_capacity(count);
    let mut rng = Xorshift32::new(seed ^ 0xdeadbeef);

    for row in 0..=rows {
        for col in 0..=cols {
            let base_x = col as f32 * piece_w;
            let base_y = row as f32 * piece_h;

            // Border intersections are never displaced
            let (jx, jy) = if col > 0 && col < cols && row > 0 && row < rows {
                let jx = (rng.next_f32() * 2.0 - 1.0) * jitter * piece_w;
                let jy = (rng.next_f32() * 2.0 - 1.0) * jitter * piece_h;
                (jx, jy)
            } else {
                (0.0, 0.0)
            };

            let x = (base_x + jx).clamp(0.0, img_w as f32);
            let y = (base_y + jy).clamp(0.0, img_h as f32);
            pts.push(Point::new(x, y));
        }
    }
    pts
}

/// Returns tab directions for horizontal internal edges.
/// Shape: (rows-1) × cols, value +1 or -1.
fn build_h_tabs(rows: u32, cols: u32, seed: u32) -> Vec<f32> {
    let count = ((rows - 1) * cols) as usize;
    let mut rng = Xorshift32::new(seed ^ 0x12345678);
    (0..count)
        .map(|_| if rng.next_bool() { 1.0 } else { -1.0 })
        .collect()
}

/// Returns tab directions for vertical internal edges.
/// Shape: rows × (cols-1), value +1 or -1.
fn build_v_tabs(rows: u32, cols: u32, seed: u32) -> Vec<f32> {
    let count = (rows * (cols - 1)) as usize;
    let mut rng = Xorshift32::new(seed ^ 0x87654321);
    (0..count)
        .map(|_| if rng.next_bool() { 1.0 } else { -1.0 })
        .collect()
}

/// Draw straight border lines along the image edges.
fn draw_border_edges(image: &mut RgbaImage, w: u32, h: u32, width: f32, color: [u8; 4]) {
    let corners = [
        Point::new(0.0, 0.0),
        Point::new(w as f32, 0.0),
        Point::new(w as f32, h as f32),
        Point::new(0.0, h as f32),
    ];
    // top, right, bottom, left
    let edges = [(0, 1), (1, 2), (2, 3), (3, 0)];
    for (i, j) in edges {
        draw_polyline(image, &[corners[i], corners[j]], width, color);
    }
}

/// Apply subtle 3D shading to each puzzle piece.
/// Uses a simple inner-shadow approach: blur the piece boundaries and darken/lighten.
fn apply_shading(
    image: &mut RgbaImage,
    intersections: &[Point],
    rows: u32,
    cols: u32,
    strength: f32,
) {
    let (w, h) = image.dimensions();

    // Build a simple shadow map: gradient from piece borders inward
    // Approximate: for each pixel, compute distance to nearest grid line
    // and apply darkening/lightening based on position relative to piece center

    // Simple approach: create a "normal map" per piece based on its bounding box center
    // Light from top-left (315°): pixels near top-left edge are lighter, bottom-right darker

    let shadow_amt = strength * 40.0; // max darkening addend
    let highlight_amt = strength * 40.0;
    let fade_px = 8.0f32; // shadow fades over this many pixels

    for py in 0..h {
        for px in 0..w {
            // Find which piece this pixel belongs to (approximate with base grid)
            // For simplicity, use the base grid (not jittered intersections)
            let col = (px as f32 / (w as f32 / cols as f32)).floor() as u32;
            let row = (py as f32 / (h as f32 / rows as f32)).floor() as u32;
            let col = col.min(cols - 1);
            let row = row.min(rows - 1);

            // Get piece bounding box from intersections
            let tl = intersections[(row * (cols + 1) + col) as usize];
            let br = intersections[((row + 1) * (cols + 1) + col + 1) as usize];

            // Distance from each edge
            let dist_left = (px as f32 - tl.x).max(0.0);
            let dist_top = (py as f32 - tl.y).max(0.0);
            let dist_right = (br.x - px as f32).max(0.0);
            let dist_bottom = (br.y - py as f32).max(0.0);

            // Highlight: near top-left edges
            let h_factor = {
                let d = dist_left.min(dist_top).min(fade_px);
                (1.0 - d / fade_px) * highlight_amt
            };

            // Shadow: near bottom-right edges
            let s_factor = {
                let d = dist_right.min(dist_bottom).min(fade_px);
                (1.0 - d / fade_px) * shadow_amt
            };

            let pixel = image.get_pixel_mut(px, py);
            pixel[0] = ((pixel[0] as f32 + h_factor - s_factor).clamp(0.0, 255.0)) as u8;
            pixel[1] = ((pixel[1] as f32 + h_factor - s_factor).clamp(0.0, 255.0)) as u8;
            pixel[2] = ((pixel[2] as f32 + h_factor - s_factor).clamp(0.0, 255.0)) as u8;
        }
    }
}

/// Simple xorshift32 RNG for deterministic tab directions.
pub(crate) struct Xorshift32(u32);

impl Xorshift32 {
    pub(crate) fn new(seed: u32) -> Self {
        Self(if seed == 0 { 1 } else { seed })
    }

    fn next_u32(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }

    fn next_bool(&mut self) -> bool {
        self.next_u32() & 1 == 1
    }

    fn next_f32(&mut self) -> f32 {
        self.next_u32() as f32 / u32::MAX as f32
    }
}

#[cfg(test)]
#[path = "puzzle_tests.rs"]
mod tests;
