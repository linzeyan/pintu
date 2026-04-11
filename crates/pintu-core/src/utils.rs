use image::{DynamicImage, GenericImageView, GrayImage, RgbaImage};

/// Convert RGBA image to f32 grayscale buffer (values in [0.0, 1.0]).
/// Uses ITU-R BT.601 luma coefficients.
pub fn to_grayscale_f32(img: &RgbaImage) -> Vec<f32> {
    let (w, h) = img.dimensions();
    let mut out = vec![0.0f32; (w * h) as usize];
    for (i, px) in img.pixels().enumerate() {
        let r = px[0] as f32 / 255.0;
        let g = px[1] as f32 / 255.0;
        let b = px[2] as f32 / 255.0;
        out[i] = 0.299 * r + 0.587 * g + 0.114 * b;
    }
    out
}

/// Decode raw image bytes (PNG/JPEG/WebP) into RgbaImage.
pub fn decode_image(data: &[u8]) -> Result<RgbaImage, String> {
    let img = image::load_from_memory(data).map_err(|e| format!("DECODE_FAILED: {e}"))?;
    let (w, h) = img.dimensions();
    if w > 8192 || h > 8192 {
        return Err(format!(
            "IMAGE_TOO_LARGE: Image exceeds maximum dimension of 8192px (got {w}x{h})"
        ));
    }
    Ok(img.to_rgba8())
}

/// Encode RgbaImage to PNG bytes.
pub fn encode_png_rgba(img: &RgbaImage) -> Result<Vec<u8>, String> {
    let mut buf = Vec::new();
    let dyn_img = DynamicImage::ImageRgba8(img.clone());
    // Writing to a Cursor never produces I/O errors; map_err covers the unreachable path.
    dyn_img
        .write_to(&mut std::io::Cursor::new(&mut buf), image::ImageFormat::Png)
        .expect("PNG encoding to an in-memory buffer should never fail");
    Ok(buf)
}

/// Encode GrayImage to PNG bytes.
pub fn encode_png_gray(img: &GrayImage) -> Result<Vec<u8>, String> {
    let mut buf = Vec::new();
    let dyn_img = DynamicImage::ImageLuma8(img.clone());
    dyn_img
        .write_to(&mut std::io::Cursor::new(&mut buf), image::ImageFormat::Png)
        .expect("PNG encoding to an in-memory buffer should never fail");
    Ok(buf)
}

#[cfg(test)]
#[path = "utils_tests.rs"]
mod tests;
