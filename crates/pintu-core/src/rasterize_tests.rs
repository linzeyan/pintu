use super::*;
use image::{ImageBuffer, Rgba};

fn white_image(w: u32, h: u32) -> RgbaImage {
    ImageBuffer::from_pixel(w, h, Rgba([255u8, 255, 255, 255]))
}

fn black_image(w: u32, h: u32) -> RgbaImage {
    ImageBuffer::from_pixel(w, h, Rgba([0u8, 0, 0, 255]))
}

fn pt(x: f32, y: f32) -> Point {
    Point::new(x, y)
}

// ── draw_polyline ──────────────────────────────────────────────────────────

#[test]
fn test_draw_polyline_no_points_noop() {
    let mut img = white_image(10, 10);
    draw_polyline(&mut img, &[], 2.0, [0, 0, 0, 255]);
    assert_eq!(img.get_pixel(5, 5)[0], 255, "empty points: image unchanged");
}

#[test]
fn test_draw_polyline_one_point_noop() {
    let mut img = white_image(10, 10);
    draw_polyline(&mut img, &[pt(5.0, 5.0)], 2.0, [0, 0, 0, 255]);
    assert_eq!(img.get_pixel(5, 5)[0], 255, "single point: image unchanged");
}

#[test]
fn test_draw_polyline_paints_pixels() {
    let mut img = white_image(20, 20);
    let points = vec![pt(2.0, 10.0), pt(18.0, 10.0)];
    draw_polyline(&mut img, &points, 2.0, [0, 0, 0, 255]);
    // Center of the line should now be dark
    let center = img.get_pixel(10, 10);
    assert!(center[0] < 255, "center of line should be painted");
}

#[test]
fn test_draw_polyline_multipoint() {
    let mut img = white_image(30, 30);
    let points = vec![pt(5.0, 5.0), pt(15.0, 15.0), pt(25.0, 5.0)];
    draw_polyline(&mut img, &points, 1.5, [0, 0, 0, 255]);
    // Just verify no panic and some pixels are painted
    let painted = img.pixels().filter(|p| p[0] < 255).count();
    assert!(painted > 0);
}

// ── draw_thick_line zero-length ────────────────────────────────────────────

#[test]
fn test_draw_polyline_zero_length_segment_noop() {
    // Two identical points → zero-length segment → no pixels painted.
    let mut img = white_image(10, 10);
    draw_polyline(&mut img, &[pt(5.0, 5.0), pt(5.0, 5.0)], 2.0, [0, 0, 0, 255]);
    // Image should be unchanged (all white) because segment_dist for a
    // degenerate segment still works, but draw_thick_line returns early.
    // Actually draw_thick_line returns early when len < 0.001.
    assert_eq!(img.get_pixel(5, 5)[0], 255);
}

// ── segment_dist ──────────────────────────────────────────────────────────

#[test]
fn test_segment_dist_on_segment() {
    let p0 = pt(0.0, 0.0);
    let p1 = pt(10.0, 0.0);
    // Point on the segment at x=5
    let d = segment_dist(5.0, 0.0, p0, p1);
    assert!(d < 0.001);
}

#[test]
fn test_segment_dist_perpendicular() {
    let p0 = pt(0.0, 0.0);
    let p1 = pt(10.0, 0.0);
    let d = segment_dist(5.0, 3.0, p0, p1);
    assert!((d - 3.0).abs() < 0.001);
}

#[test]
fn test_segment_dist_beyond_endpoint_clamped() {
    let p0 = pt(0.0, 0.0);
    let p1 = pt(10.0, 0.0);
    // Point beyond p1
    let d = segment_dist(15.0, 0.0, p0, p1);
    assert!((d - 5.0).abs() < 0.001);
}

#[test]
fn test_segment_dist_degenerate_segment() {
    // p0 == p1 → uses point-to-point distance fallback
    let p = pt(3.0, 4.0);
    let d = segment_dist(0.0, 0.0, p, p);
    assert!((d - 5.0).abs() < 0.001); // 3-4-5 triangle
}

// ── blend_pixel ───────────────────────────────────────────────────────────

#[test]
fn test_blend_pixel_full_alpha_overwrites() {
    let mut img = white_image(4, 4);
    blend_pixel(&mut img, 2, 2, [0, 0, 0, 255]);
    let p = img.get_pixel(2, 2);
    assert_eq!(p[0], 0);
    assert_eq!(p[3], 255);
}

#[test]
fn test_blend_pixel_zero_alpha_noop() {
    let mut img = white_image(4, 4);
    blend_pixel(&mut img, 2, 2, [0, 0, 0, 0]);
    let p = img.get_pixel(2, 2);
    assert_eq!(p[0], 255, "alpha=0 should not change the pixel");
}

#[test]
fn test_blend_pixel_half_alpha() {
    let mut img = black_image(4, 4);
    blend_pixel(&mut img, 2, 2, [255, 255, 255, 128]);
    let p = img.get_pixel(2, 2);
    // ~50% blend of white over black
    assert!(
        p[0] > 0 && p[0] < 255,
        "half-alpha blend should be in-between"
    );
}

#[test]
fn test_blend_pixel_sets_alpha_to_255() {
    let mut img: RgbaImage = ImageBuffer::from_pixel(4, 4, Rgba([0u8, 0, 0, 0]));
    blend_pixel(&mut img, 1, 1, [100, 100, 100, 200]);
    assert_eq!(img.get_pixel(1, 1)[3], 255);
}

// ── Line on image boundary ─────────────────────────────────────────────────

#[test]
fn test_draw_line_clipped_to_image_bounds() {
    let mut img = white_image(10, 10);
    // Line mostly outside image bounds
    draw_polyline(
        &mut img,
        &[pt(-5.0, 5.0), pt(5.0, 5.0)],
        2.0,
        [0, 0, 0, 255],
    );
    // Should not panic; some pixels near left edge should be painted
    let painted = img.pixels().filter(|p| p[0] < 255).count();
    assert!(painted > 0);
}
