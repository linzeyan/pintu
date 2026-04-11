use image::{GrayImage, ImageBuffer, RgbaImage};

use crate::{blur::gaussian_blur, edge::canny, morphology::dilate, utils::to_grayscale_f32};

pub struct ColoringParams {
    pub blur_sigma: f32,
    pub edge_low: f32,
    pub edge_high: f32,
    pub line_thickness: u8,
    /// true = black lines on white background (standard coloring page)
    pub invert: bool,
}

impl Default for ColoringParams {
    fn default() -> Self {
        Self {
            blur_sigma: 1.4,
            edge_low: 0.2,
            edge_high: 0.6,
            line_thickness: 1,
            invert: true,
        }
    }
}

pub fn process(image: &RgbaImage, params: &ColoringParams) -> GrayImage {
    let (w, h) = image.dimensions();

    let gray = to_grayscale_f32(image);
    let blurred = gaussian_blur(&gray, w, h, params.blur_sigma);
    let edges = canny(&blurred, w, h, params.edge_low, params.edge_high);
    let thickened_edges = dilate(&edges, w, h, params.line_thickness);
    let final_buf: Vec<u8> = if params.invert {
        thickened_edges.iter().map(|&v| 255 - v).collect()
    } else {
        thickened_edges
    };
    ImageBuffer::from_raw(w, h, final_buf).expect("buffer size mismatch")
}

#[cfg(test)]
#[path = "coloring_tests.rs"]
mod tests;
