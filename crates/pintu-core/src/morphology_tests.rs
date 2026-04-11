use super::*;

fn center_pixel(w: usize, h: usize) -> Vec<u8> {
    let mut buf = vec![0u8; w * h];
    buf[(h / 2) * w + (w / 2)] = 255;
    buf
}

#[test]
fn test_single_pixel_dilates_to_3x3() {
    let (w, h) = (5usize, 5usize);
    let buf = center_pixel(w, h);
    let out = dilate(&buf, w as u32, h as u32, 1);
    let cx = w / 2;
    let cy = h / 2;
    for dy in -1isize..=1 {
        for dx in -1isize..=1 {
            let idx = (cy as isize + dy) as usize * w + (cx as isize + dx) as usize;
            assert_eq!(out[idx], 255, "3x3 neighborhood should be 255");
        }
    }
    // Pixels outside the 3x3 should remain 0
    assert_eq!(out[0], 0);
    assert_eq!(out[w * h - 1], 0);
}

#[test]
fn test_zero_passes_returns_unchanged() {
    let (w, h) = (5usize, 5usize);
    let buf = center_pixel(w, h);
    let out = dilate(&buf, w as u32, h as u32, 0);
    assert_eq!(out, buf);
}

#[test]
fn test_multiple_passes_expand_further() {
    let (w, h) = (9usize, 9usize);
    let buf = center_pixel(w, h);
    let out1 = dilate(&buf, w as u32, h as u32, 1);
    let out2 = dilate(&buf, w as u32, h as u32, 2);
    let count1 = out1.iter().filter(|&&v| v == 255).count();
    let count2 = out2.iter().filter(|&&v| v == 255).count();
    assert!(count2 > count1, "more passes should expand dilation");
}

#[test]
fn test_all_zero_stays_zero() {
    let buf = vec![0u8; 25];
    let out = dilate(&buf, 5, 5, 2);
    assert!(out.iter().all(|&v| v == 0));
}

#[test]
fn test_all_255_stays_255() {
    let buf = vec![255u8; 25];
    let out = dilate(&buf, 5, 5, 1);
    assert!(out.iter().all(|&v| v == 255));
}

#[test]
fn test_border_pixel_dilates_without_panic() {
    // Pixel at (0,0) — out-of-bounds neighbors must be handled gracefully.
    let (w, h) = (4usize, 4usize);
    let mut buf = vec![0u8; w * h];
    buf[0] = 255; // top-left corner
    let out = dilate(&buf, w as u32, h as u32, 1);
    assert_eq!(out[0], 255);
    assert_eq!(out[1], 255);
    assert_eq!(out[w], 255);
    assert_eq!(out[w + 1], 255);
}
