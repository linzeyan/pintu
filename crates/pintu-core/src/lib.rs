mod bezier;
mod blur;
mod coloring;
mod edge;
mod morphology;
mod puzzle;
mod rasterize;
mod utils;

use wasm_bindgen::prelude::*;

#[wasm_bindgen(start)]
pub fn init() {
    #[cfg(feature = "console_error_panic_hook")]
    console_error_panic_hook::set_once();
}

// ── Inner functions (testable on native target) ────────────────────────────────

pub(crate) fn coloring_page_inner(
    image_data: &[u8],
    blur_sigma: f32,
    edge_low: f32,
    edge_high: f32,
    line_thickness: u8,
    invert: bool,
) -> Result<Vec<u8>, String> {
    if edge_low >= edge_high {
        return Err("INVALID_PARAMS: Low threshold must be less than high threshold".into());
    }
    if !(0.5..=5.0).contains(&blur_sigma) {
        return Err("INVALID_PARAMS: blur_sigma must be between 0.5 and 5.0".into());
    }
    let rgba = utils::decode_image(image_data)?;
    let params = coloring::ColoringParams {
        blur_sigma,
        edge_low,
        edge_high,
        line_thickness,
        invert,
    };
    let result = coloring::process(&rgba, &params);
    utils::encode_png_gray(&result)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn puzzle_effect_inner(
    image_data: &[u8],
    rows: u8,
    cols: u8,
    tab_size: f32,
    complexity: f32,
    border_width: f32,
    border_color: [u8; 3],
    shadow_strength: f32,
    jitter: f32,
    seed: u32,
) -> Result<Vec<u8>, String> {
    if !(3..=20).contains(&rows) || !(3..=20).contains(&cols) {
        return Err("INVALID_PARAMS: rows/cols must be between 3 and 20".into());
    }
    if !(0.0..=1.0).contains(&complexity) {
        return Err("INVALID_PARAMS: complexity must be between 0.0 and 1.0".into());
    }
    let rgba = utils::decode_image(image_data)?;
    let (w, h) = rgba.dimensions();
    let piece_w = w / cols as u32;
    let piece_h = h / rows as u32;
    if piece_w < 20 || piece_h < 20 {
        return Err(format!(
            "IMAGE_TOO_SMALL: Image too small for {rows}x{cols} grid. Minimum piece size is 20px."
        ));
    }
    let params = puzzle::PuzzleParams {
        rows,
        cols,
        tab_size,
        complexity,
        border_width,
        border_color,
        shadow_strength,
        jitter,
        seed,
    };
    let result = puzzle::process(&rgba, &params);
    utils::encode_png_rgba(&result)
}

pub(crate) fn image_dimensions_inner(image_data: &[u8]) -> Result<Vec<u32>, String> {
    let rgba = utils::decode_image(image_data)?;
    let (w, h) = rgba.dimensions();
    Ok(vec![w, h])
}

// ── WASM exports (thin wrappers) ───────────────────────────────────────────────

#[wasm_bindgen]
pub fn generate_coloring_page(
    image_data: &[u8],
    blur_sigma: f32,
    edge_low: f32,
    edge_high: f32,
    line_thickness: u8,
    invert: bool,
) -> Result<Vec<u8>, JsValue> {
    coloring_page_inner(
        image_data,
        blur_sigma,
        edge_low,
        edge_high,
        line_thickness,
        invert,
    )
    .map_err(|e| string_to_js_error(&e))
}

#[wasm_bindgen]
#[allow(clippy::too_many_arguments)]
pub fn generate_puzzle_effect(
    image_data: &[u8],
    rows: u8,
    cols: u8,
    tab_size: f32,
    complexity: f32,
    border_width: f32,
    border_color_r: u8,
    border_color_g: u8,
    border_color_b: u8,
    shadow_strength: f32,
    jitter: f32,
    seed: u32,
) -> Result<Vec<u8>, JsValue> {
    puzzle_effect_inner(
        image_data,
        rows,
        cols,
        tab_size,
        complexity,
        border_width,
        [border_color_r, border_color_g, border_color_b],
        shadow_strength,
        jitter,
        seed,
    )
    .map_err(|e| string_to_js_error(&e))
}

#[wasm_bindgen]
pub fn get_image_dimensions(image_data: &[u8]) -> Result<Vec<u32>, JsValue> {
    image_dimensions_inner(image_data).map_err(|e| string_to_js_error(&e))
}

fn string_to_js_error(msg: &str) -> JsValue {
    #[cfg(target_arch = "wasm32")]
    {
        JsValue::from_str(msg)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = msg;
        JsValue::NULL
    }
}

// ── Tests ──────────────────────────────────────────────────────────────────────

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
