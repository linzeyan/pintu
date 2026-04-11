use image::RgbaImage;

use crate::{
    bezier::{EdgeProfile, Point, generate_edge_path_with_profile},
    rasterize::draw_polyline,
};

pub struct PuzzleParams {
    pub rows: u8,
    pub cols: u8,
    pub tab_size: f32,
    pub complexity: f32,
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
            complexity: 0.35,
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
    let mut h_shape_rng = Xorshift32::new(params.seed ^ 0xa5a5_5a5a);
    let mut v_shape_rng = Xorshift32::new(params.seed ^ 0x5a5a_a5a5);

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
            let edge_len = (p1.x - p0.x).hypot(p1.y - p0.y);
            let profile = make_edge_profile(
                &mut h_shape_rng,
                params.complexity,
                edge_len,
                params.border_width,
            );
            let path = generate_edge_path_with_profile(p0, p1, tab_dir, params.tab_size, profile);
            draw_polyline(&mut output, &path, params.border_width, border_color);
        }
    }

    // Vertical internal edges (between cols)
    for row in 0..rows {
        for col in 1..cols {
            let p0 = intersections[(row * (cols + 1) + col) as usize];
            let p1 = intersections[((row + 1) * (cols + 1) + col) as usize];
            let tab_dir = v_tabs[(row * (cols - 1) + col - 1) as usize];
            let edge_len = (p1.x - p0.x).hypot(p1.y - p0.y);
            let profile = make_edge_profile(
                &mut v_shape_rng,
                params.complexity,
                edge_len,
                params.border_width,
            );
            let path = generate_edge_path_with_profile(p0, p1, tab_dir, params.tab_size, profile);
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
    stabilize_intersections(&mut pts, rows, cols, img_w, img_h, piece_w, piece_h);
    pts
}

// Enforce monotonic x/y progression per row/col so neighboring edges don't cross.
fn stabilize_intersections(
    pts: &mut [Point],
    rows: u32,
    cols: u32,
    img_w: u32,
    img_h: u32,
    piece_w: f32,
    piece_h: f32,
) {
    let idx = |row: u32, col: u32| -> usize { (row * (cols + 1) + col) as usize };
    let min_dx = (piece_w * 0.06).clamp(1.0, piece_w * 0.35);
    let min_dy = (piece_h * 0.06).clamp(1.0, piece_h * 0.35);

    for row in 0..=rows {
        pts[idx(row, 0)].x = 0.0;
        pts[idx(row, cols)].x = img_w as f32;
        for col in 1..cols {
            let prev = pts[idx(row, col - 1)].x;
            pts[idx(row, col)].x = pts[idx(row, col)].x.max(prev + min_dx);
        }
        for col in (1..cols).rev() {
            let next = pts[idx(row, col + 1)].x;
            pts[idx(row, col)].x = pts[idx(row, col)].x.min(next - min_dx);
        }
        for col in 1..cols {
            pts[idx(row, col)].x = pts[idx(row, col)].x.clamp(0.0, img_w as f32);
        }
    }

    for col in 0..=cols {
        pts[idx(0, col)].y = 0.0;
        pts[idx(rows, col)].y = img_h as f32;
        for row in 1..rows {
            let prev = pts[idx(row - 1, col)].y;
            pts[idx(row, col)].y = pts[idx(row, col)].y.max(prev + min_dy);
        }
        for row in (1..rows).rev() {
            let next = pts[idx(row + 1, col)].y;
            pts[idx(row, col)].y = pts[idx(row, col)].y.min(next - min_dy);
        }
        for row in 1..rows {
            pts[idx(row, col)].y = pts[idx(row, col)].y.clamp(0.0, img_h as f32);
        }
    }
}

fn make_edge_profile(
    rng: &mut Xorshift32,
    complexity: f32,
    edge_len: f32,
    border_width: f32,
) -> EdgeProfile {
    let complexity = complexity.clamp(0.0, 1.0);
    let safe_margin = (0.10 + (border_width * 1.5 / edge_len.max(1.0))).clamp(0.10, 0.28);
    let max_half = (0.5 - safe_margin).clamp(0.09, 0.24);
    let base_half = 0.145f32.min(max_half);
    let half_jitter = (rng.next_f32() * 2.0 - 1.0) * (0.065 * complexity);
    let half_width_t = (base_half + half_jitter).clamp(0.10, max_half);

    let center_jitter = (rng.next_f32() * 2.0 - 1.0) * (0.18 * complexity);
    let center_t =
        (0.5 + center_jitter).clamp(safe_margin + half_width_t, 1.0 - safe_margin - half_width_t);

    // Keep average protrusion tied to tab_size; complexity should mainly add shape diversity.
    let bulge = (1.0 + (rng.next_f32() * 2.0 - 1.0) * (0.08 * complexity)).clamp(0.88, 1.12);
    let left_shoulder =
        (0.30 + (rng.next_f32() * 2.0 - 1.0) * (0.24 * complexity)).clamp(0.18, 0.62);
    let right_shoulder =
        (0.30 + (rng.next_f32() * 2.0 - 1.0) * (0.24 * complexity)).clamp(0.18, 0.62);
    let crown = (1.16 + (rng.next_f32() * 2.0 - 1.0) * (0.26 * complexity)).clamp(1.05, 1.42);

    EdgeProfile {
        center_t,
        half_width_t,
        bulge,
        left_shoulder,
        right_shoulder,
        crown,
    }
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
