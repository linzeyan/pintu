use super::*;
use image::{ImageBuffer, Rgba};

fn solid_image(w: u32, h: u32) -> RgbaImage {
    ImageBuffer::from_pixel(w, h, Rgba([128u8, 100, 80, 255]))
}

fn default_params() -> PuzzleParams {
    PuzzleParams::default()
}

// ── Xorshift32 ─────────────────────────────────────────────────────────────

#[test]
fn test_xorshift32_seed_zero_becomes_one() {
    let mut rng = Xorshift32::new(0);
    let v = rng.next_u32();
    assert_ne!(
        v, 0,
        "seed=0 should be replaced with 1, producing non-zero output"
    );
}

#[test]
fn test_xorshift32_nonzero_seed() {
    let mut rng = Xorshift32::new(42);
    let v = rng.next_u32();
    assert_ne!(v, 0);
}

#[test]
fn test_xorshift32_deterministic() {
    let mut a = Xorshift32::new(12345);
    let mut b = Xorshift32::new(12345);
    for _ in 0..100 {
        assert_eq!(a.next_u32(), b.next_u32());
    }
}

#[test]
fn test_xorshift32_next_bool_coverage() {
    let mut rng = Xorshift32::new(1);
    let mut saw_true = false;
    let mut saw_false = false;
    for _ in 0..100 {
        let b = rng.next_bool();
        if b {
            saw_true = true;
        } else {
            saw_false = true;
        }
    }
    assert!(saw_true && saw_false);
}

#[test]
fn test_xorshift32_next_f32_in_range() {
    let mut rng = Xorshift32::new(7);
    for _ in 0..100 {
        let v = rng.next_f32();
        assert!((0.0..=1.0).contains(&v));
    }
}

// ── process ────────────────────────────────────────────────────────────────

#[test]
fn test_process_output_dimensions() {
    let img = solid_image(120, 90);
    let out = process(&img, &default_params());
    assert_eq!(out.dimensions(), (120, 90));
}

#[test]
fn test_process_shadow_zero_skips_shading() {
    let img = solid_image(120, 90);
    let params = PuzzleParams {
        shadow_strength: 0.0,
        ..default_params()
    };
    let out = process(&img, &params);
    assert_eq!(out.dimensions(), (120, 90));
}

#[test]
fn test_process_with_jitter() {
    let img = solid_image(120, 90);
    let params = PuzzleParams {
        jitter: 0.1,
        seed: 999,
        ..default_params()
    };
    let out = process(&img, &params);
    assert_eq!(out.dimensions(), (120, 90));
}

#[test]
fn test_process_deterministic_with_same_seed() {
    let img = solid_image(120, 90);
    let p = PuzzleParams {
        seed: 42,
        ..default_params()
    };
    let out1 = process(&img, &p);
    let out2 = process(&img, &p);
    assert_eq!(out1.as_raw(), out2.as_raw());
}

#[test]
fn test_process_different_seeds_differ() {
    let img = solid_image(120, 90);
    let out1 = process(
        &img,
        &PuzzleParams {
            seed: 1,
            ..default_params()
        },
    );
    let out2 = process(
        &img,
        &PuzzleParams {
            seed: 2,
            ..default_params()
        },
    );
    assert_ne!(out1.as_raw(), out2.as_raw());
}

// ── build_intersections ───────────────────────────────────────────────────

#[test]
fn test_intersections_count() {
    let rows = 3u32;
    let cols = 4u32;
    let pts = build_intersections(rows, cols, 120, 90, 30.0, 30.0, 0.0, 42);
    assert_eq!(pts.len(), ((rows + 1) * (cols + 1)) as usize);
}

#[test]
fn test_intersections_border_not_jittered() {
    // Border intersections (row=0, row=rows, col=0, col=cols) must sit exactly on grid.
    let (rows, cols) = (3u32, 4u32);
    let (iw, ih) = (120u32, 90u32);
    let (pw, ph) = (iw as f32 / cols as f32, ih as f32 / rows as f32);
    let pts = build_intersections(rows, cols, iw, ih, pw, ph, 0.15, 99);
    // Top-left corner must be exactly (0, 0)
    assert!((pts[0].x - 0.0).abs() < 0.001);
    assert!((pts[0].y - 0.0).abs() < 0.001);
    // Bottom-right corner must be exactly (iw, ih)
    let last = pts.last().unwrap();
    assert!((last.x - iw as f32).abs() < 0.001);
    assert!((last.y - ih as f32).abs() < 0.001);
}

#[test]
fn test_intersections_with_jitter_bounded() {
    let (rows, cols) = (4u32, 4u32);
    let (iw, ih) = (120u32, 120u32);
    let (pw, ph) = (30.0f32, 30.0f32);
    let pts = build_intersections(rows, cols, iw, ih, pw, ph, 0.1, 42);
    for p in &pts {
        assert!(p.x >= 0.0 && p.x <= iw as f32);
        assert!(p.y >= 0.0 && p.y <= ih as f32);
    }
}

// ── build_h_tabs / build_v_tabs ───────────────────────────────────────────

#[test]
fn test_h_tabs_count() {
    let tabs = build_h_tabs(4, 6, 42);
    assert_eq!(tabs.len(), (3 * 6) as usize); // (rows-1) × cols
}

#[test]
fn test_h_tabs_values_are_plus_or_minus_one() {
    let tabs = build_h_tabs(4, 6, 42);
    for &t in &tabs {
        assert!(t == 1.0 || t == -1.0);
    }
}

#[test]
fn test_v_tabs_count() {
    let tabs = build_v_tabs(4, 6, 42);
    assert_eq!(tabs.len(), (4 * 5) as usize); // rows × (cols-1)
}

#[test]
fn test_v_tabs_values_are_plus_or_minus_one() {
    let tabs = build_v_tabs(4, 6, 42);
    for &t in &tabs {
        assert!(t == 1.0 || t == -1.0);
    }
}

// ── apply_shading ─────────────────────────────────────────────────────────

#[test]
fn test_shading_modifies_pixels() {
    let img = solid_image(120, 90);
    let mut output = img.clone();
    let rows = 4u32;
    let cols = 6u32;
    let pw = 120.0 / cols as f32;
    let ph = 90.0 / rows as f32;
    let intersections = build_intersections(rows, cols, 120, 90, pw, ph, 0.0, 42);
    apply_shading(&mut output, &intersections, rows, cols, 1.0);
    // With full strength, pixels should differ from original
    let diff = output
        .as_raw()
        .iter()
        .zip(img.as_raw().iter())
        .filter(|(a, b)| a != b)
        .count();
    assert!(diff > 0, "shading should modify at least some pixels");
}
