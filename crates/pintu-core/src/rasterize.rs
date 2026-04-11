use image::RgbaImage;

use crate::bezier::Point;

/// Draw a polyline onto an RGBA image with the given stroke width and color.
pub fn draw_polyline(image: &mut RgbaImage, points: &[Point], width: f32, color: [u8; 4]) {
    if points.len() < 2 {
        return;
    }
    for w in points.windows(2) {
        draw_thick_line(image, w[0], w[1], width, color);
    }
}

fn draw_thick_line(image: &mut RgbaImage, p0: Point, p1: Point, width: f32, color: [u8; 4]) {
    let (img_w, img_h) = image.dimensions();
    let half = width / 2.0;

    let dx = p1.x - p0.x;
    let dy = p1.y - p0.y;
    let len = (dx * dx + dy * dy).sqrt();
    if len < 0.001 {
        return;
    }

    let px = -dy / len;
    let py = dx / len;

    let corners = [
        (p0.x + px * half, p0.y + py * half),
        (p0.x - px * half, p0.y - py * half),
        (p1.x + px * half, p1.y + py * half),
        (p1.x - px * half, p1.y - py * half),
    ];
    let min_x = corners
        .iter()
        .map(|c| c.0)
        .fold(f32::INFINITY, f32::min)
        .floor() as i32
        - 1;
    let max_x = corners
        .iter()
        .map(|c| c.0)
        .fold(f32::NEG_INFINITY, f32::max)
        .ceil() as i32
        + 1;
    let min_y = corners
        .iter()
        .map(|c| c.1)
        .fold(f32::INFINITY, f32::min)
        .floor() as i32
        - 1;
    let max_y = corners
        .iter()
        .map(|c| c.1)
        .fold(f32::NEG_INFINITY, f32::max)
        .ceil() as i32
        + 1;

    let min_x = min_x.max(0) as u32;
    let max_x = (max_x as u32).min(img_w - 1);
    let min_y = min_y.max(0) as u32;
    let max_y = (max_y as u32).min(img_h - 1);

    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let dist = segment_dist(x as f32 + 0.5, y as f32 + 0.5, p0, p1);
            if dist <= half + 0.5 {
                let alpha = ((half + 0.5 - dist).clamp(0.0, 1.0) * color[3] as f32) as u8;
                if alpha > 0 {
                    blend_pixel(image, x, y, [color[0], color[1], color[2], alpha]);
                }
            }
        }
    }
}

/// Distance from point (px, py) to segment (p0, p1).
pub(crate) fn segment_dist(px: f32, py: f32, p0: Point, p1: Point) -> f32 {
    let dx = p1.x - p0.x;
    let dy = p1.y - p0.y;
    let len2 = dx * dx + dy * dy;
    if len2 < 0.0001 {
        // Degenerate segment: p0 == p1, return distance to p0.
        return ((px - p0.x) * (px - p0.x) + (py - p0.y) * (py - p0.y)).sqrt();
    }
    let t = ((px - p0.x) * dx + (py - p0.y) * dy) / len2;
    let t = t.clamp(0.0, 1.0);
    let cx = p0.x + t * dx;
    let cy = p0.y + t * dy;
    ((px - cx) * (px - cx) + (py - cy) * (py - cy)).sqrt()
}

/// Alpha-blend a color onto an existing pixel.
pub(crate) fn blend_pixel(image: &mut RgbaImage, x: u32, y: u32, color: [u8; 4]) {
    let px = image.get_pixel_mut(x, y);
    let a = color[3] as f32 / 255.0;
    px[0] = (color[0] as f32 * a + px[0] as f32 * (1.0 - a)) as u8;
    px[1] = (color[1] as f32 * a + px[1] as f32 * (1.0 - a)) as u8;
    px[2] = (color[2] as f32 * a + px[2] as f32 * (1.0 - a)) as u8;
    px[3] = 255;
}

#[cfg(test)]
#[path = "rasterize_tests.rs"]
mod tests;
