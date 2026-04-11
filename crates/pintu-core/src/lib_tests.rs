use super::*;
use image::{DynamicImage, ImageFormat, RgbaImage};

fn make_png(w: u32, h: u32) -> Vec<u8> {
    let img = RgbaImage::from_pixel(w, h, image::Rgba([128, 64, 32, 255]));
    let mut buf = Vec::new();
    DynamicImage::ImageRgba8(img)
        .write_to(&mut std::io::Cursor::new(&mut buf), ImageFormat::Png)
        .unwrap();
    buf
}

// ── coloring_page_inner ────────────────────────────────────────────────────

#[test]
fn test_coloring_threshold_order_error() {
    let png = make_png(50, 50);
    let err = coloring_page_inner(&png, 1.4, 0.6, 0.2, 1, true).unwrap_err();
    assert!(err.contains("INVALID_PARAMS"));
}

#[test]
fn test_coloring_blur_out_of_range_low() {
    let png = make_png(50, 50);
    let err = coloring_page_inner(&png, 0.1, 0.2, 0.6, 1, true).unwrap_err();
    assert!(err.contains("INVALID_PARAMS"));
}

#[test]
fn test_coloring_blur_out_of_range_high() {
    let png = make_png(50, 50);
    let err = coloring_page_inner(&png, 6.0, 0.2, 0.6, 1, true).unwrap_err();
    assert!(err.contains("INVALID_PARAMS"));
}

#[test]
fn test_coloring_corrupt_image() {
    let err = coloring_page_inner(b"not an image", 1.4, 0.2, 0.6, 1, true).unwrap_err();
    assert!(err.contains("DECODE_FAILED"));
}

#[test]
fn test_coloring_success() {
    let png = make_png(40, 40);
    let out = coloring_page_inner(&png, 1.4, 0.2, 0.6, 1, true).unwrap();
    assert!(!out.is_empty());
}

#[test]
fn test_coloring_image_too_large() {
    // 8193 × 1 is over the limit
    let png = make_png(8193, 1);
    let err = coloring_page_inner(&png, 1.4, 0.2, 0.6, 1, true).unwrap_err();
    assert!(err.contains("IMAGE_TOO_LARGE"));
}

// ── puzzle_effect_inner ────────────────────────────────────────────────────

#[test]
fn test_puzzle_rows_too_small() {
    let png = make_png(100, 100);
    let err =
        puzzle_effect_inner(&png, 2, 6, 0.3, 0.35, 2.0, [50, 50, 50], 0.3, 0.0, 42).unwrap_err();
    assert!(err.contains("INVALID_PARAMS"));
}

#[test]
fn test_puzzle_cols_too_large() {
    let png = make_png(100, 100);
    let err =
        puzzle_effect_inner(&png, 4, 21, 0.3, 0.35, 2.0, [50, 50, 50], 0.3, 0.0, 42).unwrap_err();
    assert!(err.contains("INVALID_PARAMS"));
}

#[test]
fn test_puzzle_complexity_out_of_range() {
    let png = make_png(100, 100);
    let err =
        puzzle_effect_inner(&png, 4, 6, 0.3, 1.5, 2.0, [50, 50, 50], 0.3, 0.0, 42).unwrap_err();
    assert!(err.contains("INVALID_PARAMS"));
}

#[test]
fn test_puzzle_corrupt_image() {
    let err =
        puzzle_effect_inner(b"bad", 4, 6, 0.3, 0.35, 2.0, [50, 50, 50], 0.3, 0.0, 42).unwrap_err();
    assert!(err.contains("DECODE_FAILED"));
}

#[test]
fn test_puzzle_image_too_small_for_grid() {
    // 60×60 / 20 cols = 3px per piece < 20px minimum
    let png = make_png(60, 60);
    let err =
        puzzle_effect_inner(&png, 4, 20, 0.3, 0.35, 2.0, [50, 50, 50], 0.3, 0.0, 42).unwrap_err();
    assert!(err.contains("IMAGE_TOO_SMALL"));
}

#[test]
fn test_puzzle_success() {
    let png = make_png(120, 90);
    let out = puzzle_effect_inner(&png, 3, 3, 0.3, 0.35, 2.0, [50, 50, 50], 0.3, 0.0, 42).unwrap();
    assert!(!out.is_empty());
}

// ── image_dimensions_inner ────────────────────────────────────────────────

#[test]
fn test_dimensions_success() {
    let png = make_png(60, 40);
    let dims = image_dimensions_inner(&png).unwrap();
    assert_eq!(dims, vec![60, 40]);
}

#[test]
fn test_dimensions_corrupt() {
    let err = image_dimensions_inner(b"garbage").unwrap_err();
    assert!(err.contains("DECODE_FAILED"));
}

// ── WASM wrappers ─────────────────────────────────────────────────────────
//
// On non-wasm32 targets, JsValue::from_str panics. We only call the
// success paths here. Error paths are fully covered by the inner function
// tests above.

#[test]
fn test_wasm_init_does_not_panic() {
    // On native, console_error_panic_hook is a no-op.
    init();
}

#[test]
fn test_wasm_generate_coloring_page_ok() {
    let png = make_png(40, 40);
    let out = generate_coloring_page(&png, 1.4, 0.2, 0.6, 1, true).unwrap();
    assert!(!out.is_empty());
}

#[test]
fn test_wasm_generate_puzzle_effect_ok() {
    let png = make_png(120, 90);
    let out = generate_puzzle_effect(&png, 3, 3, 0.3, 0.35, 2.0, 50, 50, 50, 0.3, 0.0, 42).unwrap();
    assert!(!out.is_empty());
}

#[test]
fn test_wasm_get_image_dimensions_ok() {
    let png = make_png(30, 20);
    let dims = get_image_dimensions(&png).unwrap();
    assert_eq!(dims, vec![30, 20]);
}

#[test]
fn test_wasm_generate_coloring_page_err() {
    let out = generate_coloring_page(b"bad", 1.4, 0.2, 0.6, 1, true);
    assert!(out.is_err());
}

#[test]
fn test_wasm_generate_puzzle_effect_err() {
    let out = generate_puzzle_effect(b"bad", 4, 6, 0.3, 0.35, 2.0, 50, 50, 50, 0.3, 0.0, 42);
    assert!(out.is_err());
}

#[test]
fn test_wasm_get_image_dimensions_err() {
    let out = get_image_dimensions(b"bad");
    assert!(out.is_err());
}
