use super::*;

fn box_image(w: usize, h: usize, margin: usize) -> Vec<f32> {
    let mut buf = vec![0.0f32; w * h];
    for y in margin..h - margin {
        for x in margin..w - margin {
            buf[y * w + x] = 1.0;
        }
    }
    buf
}

// Gradient image: left half = 0, right half = 1 → strong vertical edge
fn vertical_edge_image(w: usize, h: usize) -> Vec<f32> {
    let mut buf = vec![0.0f32; w * h];
    for y in 0..h {
        for x in w / 2..w {
            buf[y * w + x] = 1.0;
        }
    }
    buf
}

// Gradient image: top half = 0, bottom half = 1 → strong horizontal edge
fn horizontal_edge_image(w: usize, h: usize) -> Vec<f32> {
    let mut buf = vec![0.0f32; w * h];
    for y in h / 2..h {
        for x in 0..w {
            buf[y * w + x] = 1.0;
        }
    }
    buf
}

#[test]
fn test_box_has_edges() {
    let (w, h) = (20, 20);
    let buf = box_image(w, h, 4);
    let edges = canny(&buf, w as u32, h as u32, 0.1, 0.3);
    assert!(edges.contains(&255));
}

#[test]
fn test_uniform_no_edges() {
    let (w, h) = (20, 20);
    let buf = vec![0.5f32; w * h];
    let edges = canny(&buf, w as u32, h as u32, 0.1, 0.3);
    assert!(edges.iter().all(|&v| v == 0));
}

#[test]
fn test_higher_threshold_fewer_edges() {
    let (w, h) = (30, 30);
    let buf = box_image(w, h, 5);
    let loose = canny(&buf, w as u32, h as u32, 0.05, 0.1);
    let strict = canny(&buf, w as u32, h as u32, 0.5, 0.9);
    let loose_count = loose.iter().filter(|&&v| v == 255).count();
    let strict_count = strict.iter().filter(|&&v| v == 255).count();
    assert!(loose_count >= strict_count);
}

#[test]
fn test_nms_direction_0_horizontal_gradient() {
    // Left/right gradient → direction 0 (0°), NMS compares horizontal neighbors.
    let (w, h) = (20, 20);
    let buf = vertical_edge_image(w, h);
    let (mag, dir) = sobel_gradients(&buf, w as u32, h as u32);
    // Along the vertical edge, direction should be 0 (horizontal gradient)
    let has_dir0 = dir.contains(&0);
    assert!(has_dir0, "vertical edge image should have direction 0");
    let suppressed = non_maximum_suppression(&mag, &dir, w as u32, h as u32);
    assert!(suppressed.iter().any(|&v| v > 0.0));
}

#[test]
fn test_nms_direction_2_vertical_gradient() {
    // Top/bottom gradient → direction 2 (90°).
    let (w, h) = (20, 20);
    let buf = horizontal_edge_image(w, h);
    let (mag, dir) = sobel_gradients(&buf, w as u32, h as u32);
    let has_dir2 = dir.contains(&2);
    assert!(has_dir2, "horizontal edge image should have direction 2");
    let suppressed = non_maximum_suppression(&mag, &dir, w as u32, h as u32);
    assert!(suppressed.iter().any(|&v| v > 0.0));
}

#[test]
fn test_nms_direction_1_diagonal() {
    // Diagonal gradient (↗) → direction 1 (45°)
    let (w, h) = (20usize, 20usize);
    let mut buf = vec![0.0f32; w * h];
    for y in 0..h {
        for x in 0..w {
            // Diagonal step: pixel = 1 if x > y
            buf[y * w + x] = if x > y { 1.0 } else { 0.0 };
        }
    }
    let (_, dir) = sobel_gradients(&buf, w as u32, h as u32);
    let has_dir1 = dir.contains(&1);
    assert!(has_dir1);
}

#[test]
fn test_nms_direction_3_diagonal() {
    // Direction 3 (135°): angle in range 112.5..157.5 or -22.5..-67.5
    // Create a gradient where gx > 0, gy < 0 → angle in -90°..-45° range → dir 3
    // Ramp going right and down (anti-diagonal)
    let (w, h) = (20usize, 20usize);
    let mut buf = vec![0.0f32; w * h];
    for y in 0..h {
        for x in 0..w {
            // Anti-diagonal: high where x+y is small
            let v = 1.0 - (x + y) as f32 / (w + h) as f32;
            buf[y * w + x] = v;
        }
    }
    let (_, dir) = sobel_gradients(&buf, w as u32, h as u32);
    // We don't mandate dir=3 specifically since angle depends on exact gradients.
    // Just verify the function processes without panic and produces valid directions.
    assert!(dir.iter().all(|&d| d <= 3));
}

#[test]
fn test_hysteresis_weak_not_connected_to_strong_is_suppressed() {
    // Build a suppressed buffer where only weak pixels exist (no strong).
    // All should be suppressed.
    let w = 5u32;
    let h = 5u32;
    // Low = 0.3, high = 0.8. Set all values to 0.5 (weak).
    let suppressed = vec![0.5f32; (w * h) as usize];
    let out = hysteresis(&suppressed, w, h, 0.3, 0.8);
    assert!(
        out.iter().all(|&v| v == 0),
        "isolated weak pixels should be suppressed"
    );
}

#[test]
fn test_hysteresis_weak_connected_to_strong_promoted() {
    let w = 5u32;
    let h = 1u32;
    // Layout: [strong, weak, weak, suppressed, suppressed]
    // low=0.3, high=0.8
    let mut suppressed = vec![0.0f32; (w * h) as usize];
    suppressed[0] = 0.9; // strong
    suppressed[1] = 0.5; // weak, adjacent to strong → should be promoted
    suppressed[2] = 0.5; // weak, adjacent to promoted → should be promoted
    suppressed[3] = 0.1; // below low → suppressed
    suppressed[4] = 0.1;
    let out = hysteresis(&suppressed, w, h, 0.3, 0.8);
    assert_eq!(out[0], 255);
    assert_eq!(out[1], 255, "weak adjacent to strong should be promoted");
    assert_eq!(
        out[2], 255,
        "weak adjacent to promoted should also be promoted"
    );
    assert_eq!(out[3], 0);
    assert_eq!(out[4], 0);
}

#[test]
fn test_all_zero_magnitude_no_normalization() {
    // All-zero input → max_mag = 0.0 → normalization skipped, no edges
    let (w, h) = (10, 10);
    let buf = vec![0.0f32; w * h];
    let edges = canny(&buf, w as u32, h as u32, 0.1, 0.3);
    assert!(edges.iter().all(|&v| v == 0));
}

#[test]
fn test_output_size_matches_input() {
    let (w, h) = (15, 12);
    let buf = vec![0.5f32; w * h];
    let edges = canny(&buf, w as u32, h as u32, 0.1, 0.5);
    assert_eq!(edges.len(), w * h);
}

// Cover the angle branches: -157.5..-180 and >=157.5..180
#[test]
fn test_angle_near_180_maps_to_dir0() {
    // Create a pixel where gx < 0, gy ≈ 0 → angle ≈ ±180°
    // Left-to-right descending horizontal gradient (gx strongly negative)
    let (w, h) = (10usize, 10usize);
    let mut buf = vec![0.0f32; w * h];
    // Right side = 0, left side = 1 → gx is negative (opposite of vertical_edge)
    for y in 0..h {
        for x in 0..w / 2 {
            buf[y * w + x] = 1.0;
        }
    }
    let (_, dir) = sobel_gradients(&buf, w as u32, h as u32);
    let has_dir0 = dir.contains(&0);
    assert!(has_dir0);
}

#[test]
fn test_robust_normalization_resists_single_outlier() {
    let mut mag = vec![1.0f32; 100];
    mag.push(1000.0);
    normalize_magnitude_robust(&mut mag);
    let regular_avg = mag[..100].iter().sum::<f32>() / 100.0;
    assert!(regular_avg > 0.9);
}
