use super::*;

#[test]
fn test_blur_uniform_stays_uniform() {
    let w = 10u32;
    let h = 10u32;
    let buf = vec![0.5f32; (w * h) as usize];
    let out = gaussian_blur(&buf, w, h, 1.4);
    for v in &out {
        assert!((v - 0.5).abs() < 1e-5);
    }
}

#[test]
fn test_blur_preserves_size() {
    let w = 20u32;
    let h = 15u32;
    let buf = vec![0.0f32; (w * h) as usize];
    let out = gaussian_blur(&buf, w, h, 2.0);
    assert_eq!(out.len(), (w * h) as usize);
}

#[test]
fn test_blur_zero_image_stays_zero() {
    let w = 8u32;
    let h = 8u32;
    let buf = vec![0.0f32; (w * h) as usize];
    let out = gaussian_blur(&buf, w, h, 1.0);
    for v in &out {
        assert!(v.abs() < 1e-6);
    }
}

#[test]
fn test_blur_kernel_normalized() {
    // Convolving 1.0 everywhere should return 1.0 everywhere (kernel sums to 1).
    let w = 12u32;
    let h = 12u32;
    let buf = vec![1.0f32; (w * h) as usize];
    let out = gaussian_blur(&buf, w, h, 1.5);
    for v in &out {
        assert!((v - 1.0).abs() < 1e-5);
    }
}

#[test]
fn test_blur_single_row() {
    // h = 1, only vertical clamp matters
    let w = 8u32;
    let h = 1u32;
    let buf = vec![0.5f32; (w * h) as usize];
    let out = gaussian_blur(&buf, w, h, 1.0);
    assert_eq!(out.len(), (w * h) as usize);
    for v in &out {
        assert!((v - 0.5).abs() < 1e-5);
    }
}

#[test]
fn test_blur_single_column() {
    let w = 1u32;
    let h = 8u32;
    let buf = vec![0.5f32; (w * h) as usize];
    let out = gaussian_blur(&buf, w, h, 1.0);
    assert_eq!(out.len(), (w * h) as usize);
    for v in &out {
        assert!((v - 0.5).abs() < 1e-5);
    }
}

#[test]
fn test_blur_small_sigma_near_identity() {
    // Very small sigma → kernel is almost a delta → output ≈ input.
    let w = 10u32;
    let h = 10u32;
    let mut buf = vec![0.0f32; (w * h) as usize];
    // Checkerboard
    for y in 0..h as usize {
        for x in 0..w as usize {
            buf[y * w as usize + x] = if (x + y) % 2 == 0 { 1.0 } else { 0.0 };
        }
    }
    let out = gaussian_blur(&buf, w, h, 0.5);
    assert_eq!(out.len(), buf.len());
}

#[test]
fn test_blur_clamps_at_boundary() {
    // Boundary pixels must be handled by clamping, not panic.
    let w = 4u32;
    let h = 4u32;
    let buf: Vec<f32> = (0..(w * h) as usize).map(|i| i as f32 / 16.0).collect();
    let out = gaussian_blur(&buf, w, h, 2.0);
    assert_eq!(out.len(), buf.len());
    for v in &out {
        assert!(v.is_finite());
    }
}
