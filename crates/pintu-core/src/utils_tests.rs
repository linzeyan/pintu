use super::*;
use image::{ImageBuffer, Rgba};

fn make_rgba_png(w: u32, h: u32) -> Vec<u8> {
    let img: RgbaImage = ImageBuffer::from_pixel(w, h, Rgba([100u8, 150, 200, 255]));
    let mut buf = Vec::new();
    DynamicImage::ImageRgba8(img)
        .write_to(&mut std::io::Cursor::new(&mut buf), image::ImageFormat::Png)
        .unwrap();
    buf
}

// ── to_grayscale_f32 ──────────────────────────────────────────────────────

#[test]
fn test_grayscale_pure_red() {
    let img: RgbaImage = ImageBuffer::from_pixel(1, 1, Rgba([255u8, 0, 0, 255]));
    let buf = to_grayscale_f32(&img);
    assert!((buf[0] - 0.299).abs() < 0.001);
}

#[test]
fn test_grayscale_pure_green() {
    let img: RgbaImage = ImageBuffer::from_pixel(1, 1, Rgba([0u8, 255, 0, 255]));
    let buf = to_grayscale_f32(&img);
    assert!((buf[0] - 0.587).abs() < 0.001);
}

#[test]
fn test_grayscale_pure_blue() {
    let img: RgbaImage = ImageBuffer::from_pixel(1, 1, Rgba([0u8, 0, 255, 255]));
    let buf = to_grayscale_f32(&img);
    assert!((buf[0] - 0.114).abs() < 0.001);
}

#[test]
fn test_grayscale_white() {
    let img: RgbaImage = ImageBuffer::from_pixel(2, 2, Rgba([255u8, 255, 255, 255]));
    let buf = to_grayscale_f32(&img);
    for v in buf {
        assert!((v - 1.0).abs() < 0.001);
    }
}

#[test]
fn test_grayscale_black() {
    let img: RgbaImage = ImageBuffer::from_pixel(2, 2, Rgba([0u8, 0, 0, 255]));
    let buf = to_grayscale_f32(&img);
    for v in buf {
        assert!(v.abs() < 0.001);
    }
}

#[test]
fn test_grayscale_output_length() {
    let img: RgbaImage = ImageBuffer::from_pixel(5, 3, Rgba([0u8; 4]));
    let buf = to_grayscale_f32(&img);
    assert_eq!(buf.len(), 15);
}

// ── decode_image ──────────────────────────────────────────────────────────

#[test]
fn test_decode_valid_png() {
    let png = make_rgba_png(10, 8);
    let img = decode_image(&png).unwrap();
    assert_eq!(img.dimensions(), (10, 8));
}

#[test]
fn test_decode_corrupt_bytes() {
    let err = decode_image(b"this is not an image").unwrap_err();
    assert!(err.starts_with("DECODE_FAILED"));
}

#[test]
fn test_decode_empty_bytes() {
    let err = decode_image(b"").unwrap_err();
    assert!(err.starts_with("DECODE_FAILED"));
}

#[test]
fn test_decode_too_large() {
    let png = make_rgba_png(8193, 1);
    let err = decode_image(&png).unwrap_err();
    assert!(err.starts_with("IMAGE_TOO_LARGE"));
}

#[test]
fn test_decode_too_large_height() {
    let png = make_rgba_png(1, 8193);
    let err = decode_image(&png).unwrap_err();
    assert!(err.starts_with("IMAGE_TOO_LARGE"));
}

// ── encode_png_rgba ───────────────────────────────────────────────────────

#[test]
fn test_encode_rgba_roundtrip() {
    let img: RgbaImage = ImageBuffer::from_pixel(4, 4, Rgba([10u8, 20, 30, 255]));
    let bytes = encode_png_rgba(&img).unwrap();
    assert!(!bytes.is_empty());
    // Re-decode and check dimensions
    let decoded = decode_image(&bytes).unwrap();
    assert_eq!(decoded.dimensions(), (4, 4));
}

// ── encode_png_gray ───────────────────────────────────────────────────────

#[test]
fn test_encode_gray_produces_bytes() {
    use image::Luma;
    let img: GrayImage = ImageBuffer::from_pixel(4, 4, Luma([128u8]));
    let bytes = encode_png_gray(&img).unwrap();
    assert!(!bytes.is_empty());
}
