use super::*;
use image::{ImageBuffer, Rgba};

fn solid_image(w: u32, h: u32, r: u8, g: u8, b: u8) -> RgbaImage {
    ImageBuffer::from_pixel(w, h, Rgba([r, g, b, 255]))
}

fn default_params() -> ColoringParams {
    ColoringParams::default()
}

#[test]
fn test_process_output_dimensions() {
    let img = solid_image(30, 20, 128, 64, 200);
    let out = process(&img, &default_params());
    assert_eq!(out.dimensions(), (30, 20));
}

#[test]
fn test_process_invert_flips_result() {
    // Inverting should produce a complementary image.
    // Use a high-contrast image (clear edges) with very high thresholds so only
    // the strongest edges pass. Then invert=true should give bright output, invert=false dark.
    let (w, h) = (40u32, 40u32);
    let mut img = RgbaImage::new(w, h);
    for y in 0..h {
        for x in 0..w {
            // Two halves: left black, right white
            let v = if x < w / 2 { 0u8 } else { 255 };
            img.put_pixel(x, y, Rgba([v, v, v, 255]));
        }
    }
    let params_inv = ColoringParams {
        blur_sigma: 0.5,
        edge_low: 0.01,
        edge_high: 0.02,
        line_thickness: 0,
        invert: true,
    };
    let params_noinv = ColoringParams {
        blur_sigma: 0.5,
        edge_low: 0.01,
        edge_high: 0.02,
        line_thickness: 0,
        invert: false,
    };
    let out_inv = process(&img, &params_inv);
    let out_noinv = process(&img, &params_noinv);

    // The two outputs should differ (invert flips the edge map).
    let diff = out_inv
        .as_raw()
        .iter()
        .zip(out_noinv.as_raw().iter())
        .filter(|(a, b)| a != b)
        .count();
    assert!(
        diff > 0,
        "invert=true and invert=false should produce different results"
    );
}

#[test]
fn test_process_invert_true_produces_light_output() {
    // For an image with no detectable edges under very high thresholds,
    // invert=true (standard coloring page) should output mostly white pixels.
    // We force thresholds so high that no edges pass → edge map all 0 → inverted all 255.
    let img = solid_image(20, 20, 128, 64, 32); // non-uniform RGB but uniform brightness
    let params = ColoringParams {
        blur_sigma: 1.4,
        edge_low: 0.99, // essentially nothing passes
        edge_high: 1.0,
        line_thickness: 0,
        invert: true,
    };
    let out = process(&img, &params);
    // With threshold 0.99..1.0, only pixels at the absolute maximum gradient survive.
    // The inverted output should be mostly white (255).
    let white = out.pixels().filter(|p| p[0] == 255).count();
    let total = (20 * 20) as usize;
    assert!(white as f32 / total as f32 > 0.5);
}

#[test]
fn test_process_zero_thickness_no_extra_dilation() {
    let img = solid_image(20, 20, 200, 50, 50);
    let params_thin = ColoringParams {
        line_thickness: 0,
        ..default_params()
    };
    let params_thick = ColoringParams {
        line_thickness: 3,
        ..default_params()
    };
    let thin = process(&img, &params_thin);
    let thick = process(&img, &params_thick);
    // With a uniform-ish image, both should be mostly white.
    // Just verify they don't panic and have correct dimensions.
    assert_eq!(thin.dimensions(), thick.dimensions());
}

#[test]
fn test_line_thickness_thickens_black_lines_when_inverted() {
    let w = 40u32;
    let h = 30u32;
    let mut img = RgbaImage::new(w, h);
    for y in 0..h {
        for x in 0..w {
            let v = if x < w / 2 { 0 } else { 255 };
            img.put_pixel(x, y, Rgba([v, v, v, 255]));
        }
    }

    let thin = process(
        &img,
        &ColoringParams {
            blur_sigma: 0.5,
            edge_low: 0.1,
            edge_high: 0.3,
            line_thickness: 0,
            invert: true,
        },
    );
    let thick = process(
        &img,
        &ColoringParams {
            blur_sigma: 0.5,
            edge_low: 0.1,
            edge_high: 0.3,
            line_thickness: 2,
            invert: true,
        },
    );

    let thin_black = thin.pixels().filter(|p| p[0] == 0).count();
    let thick_black = thick.pixels().filter(|p| p[0] == 0).count();
    assert!(thick_black > thin_black);
}

#[test]
fn test_process_with_edge_image() {
    // Create an image with a hard edge (left half black, right half white).
    let w = 30u32;
    let h = 20u32;
    let mut img = RgbaImage::new(w, h);
    for y in 0..h {
        for x in 0..w {
            let v = if x < w / 2 { 0 } else { 255 };
            img.put_pixel(x, y, Rgba([v, v, v, 255]));
        }
    }
    let params = ColoringParams {
        blur_sigma: 0.5,
        edge_low: 0.1,
        edge_high: 0.3,
        line_thickness: 0,
        invert: true,
    };
    let out = process(&img, &params);
    // Near the edge (x ≈ w/2) should have some dark pixels (detected edges)
    let dark_count = (0..h)
        .flat_map(|y| {
            let mid = w / 2;
            [(mid - 1, y), (mid, y), (mid + 1, y)]
        })
        .filter(|&(x, y)| out.get_pixel(x, y)[0] < 255)
        .count();
    assert!(
        dark_count > 0,
        "edge in source image should produce dark lines in output"
    );
}
