/// Canny edge detection on a f32 grayscale buffer (values in [0.0, 1.0]).
/// Returns a binary mask: 255 = edge, 0 = no edge.
pub fn canny(buf: &[f32], w: u32, h: u32, low: f32, high: f32) -> Vec<u8> {
    let (magnitude, direction) = sobel_gradients(buf, w, h);
    let suppressed = non_maximum_suppression(&magnitude, &direction, w, h);
    hysteresis(&suppressed, w, h, low, high)
}

// ── Sobel ─────────────────────────────────────────────────────────────────────

fn sobel_gradients(buf: &[f32], w: u32, h: u32) -> (Vec<f32>, Vec<u8>) {
    let (w, h) = (w as usize, h as usize);
    let mut magnitude = vec![0.0f32; w * h];
    // Direction encoded as 0=0°, 1=45°, 2=90°, 3=135°
    let mut direction = vec![0u8; w * h];

    for y in 1..h - 1 {
        for x in 1..w - 1 {
            let gx = -buf[(y - 1) * w + (x - 1)]
                - 2.0 * buf[y * w + (x - 1)]
                - buf[(y + 1) * w + (x - 1)]
                + buf[(y - 1) * w + (x + 1)]
                + 2.0 * buf[y * w + (x + 1)]
                + buf[(y + 1) * w + (x + 1)];

            let gy = buf[(y - 1) * w + (x - 1)]
                + 2.0 * buf[(y - 1) * w + x]
                + buf[(y - 1) * w + (x + 1)]
                - buf[(y + 1) * w + (x - 1)]
                - 2.0 * buf[(y + 1) * w + x]
                - buf[(y + 1) * w + (x + 1)];

            let mag = (gx * gx + gy * gy).sqrt();
            let angle = gy.atan2(gx).to_degrees();

            // Quantize to 4 directions
            let dir = if !(-157.5..157.5).contains(&angle) {
                0 // 0°
            } else if angle < -112.5 {
                3 // 135°
            } else if angle < -67.5 {
                2 // 90°
            } else if angle < -22.5 {
                1 // 45°
            } else if angle < 22.5 {
                0 // 0°
            } else if angle < 67.5 {
                1 // 45°
            } else if angle < 112.5 {
                2 // 90°
            } else {
                // angle in [112.5, 157.5) — all remaining cases are 135°.
                // The first branch already handles angle >= 157.5, so this else
                // is always reached only for angle in [112.5, 157.5).
                3 // 135°
            };

            magnitude[y * w + x] = mag;
            direction[y * w + x] = dir;
        }
    }

    normalize_magnitude_robust(&mut magnitude);

    (magnitude, direction)
}

// Normalize gradient magnitudes to [0.0, 1.0] using a high percentile
// instead of raw max, so a few extreme pixels don't suppress all other edges.
fn normalize_magnitude_robust(magnitude: &mut [f32]) {
    let mut nonzero: Vec<f32> = magnitude.iter().copied().filter(|&v| v > 0.0).collect();
    if nonzero.is_empty() {
        return;
    }
    nonzero.sort_by(|a, b| a.total_cmp(b));
    let idx = ((nonzero.len() - 1) * 995) / 1000;
    let scale = nonzero[idx].max(1e-6);
    magnitude
        .iter_mut()
        .for_each(|v| *v = (*v / scale).clamp(0.0, 1.0));
}

// ── Non-Maximum Suppression ────────────────────────────────────────────────────

fn non_maximum_suppression(magnitude: &[f32], direction: &[u8], w: u32, h: u32) -> Vec<f32> {
    let (w, h) = (w as usize, h as usize);
    let mut out = vec![0.0f32; w * h];

    for y in 1..h - 1 {
        for x in 1..w - 1 {
            let idx = y * w + x;
            let mag = magnitude[idx];
            let dir = direction[idx];

            let (n1, n2) = match dir {
                0 => (magnitude[y * w + x - 1], magnitude[y * w + x + 1]),
                1 => (
                    magnitude[(y - 1) * w + x - 1],
                    magnitude[(y + 1) * w + x + 1],
                ),
                2 => (magnitude[(y - 1) * w + x], magnitude[(y + 1) * w + x]),
                _ => (
                    magnitude[(y + 1) * w + x - 1],
                    magnitude[(y - 1) * w + x + 1],
                ),
            };

            if mag >= n1 && mag >= n2 {
                out[idx] = mag;
            }
        }
    }

    out
}

// ── Hysteresis Thresholding ───────────────────────────────────────────────────

fn hysteresis(suppressed: &[f32], w: u32, h: u32, low: f32, high: f32) -> Vec<u8> {
    let (wu, hu) = (w as usize, h as usize);
    let mut out = vec![0u8; wu * hu];

    const STRONG: u8 = 2;
    const WEAK: u8 = 1;
    let mut classified = vec![0u8; wu * hu];
    for (i, &v) in suppressed.iter().enumerate() {
        if v >= high {
            classified[i] = STRONG;
        } else if v >= low {
            classified[i] = WEAK;
        }
    }

    // BFS from all strong pixels, promote connected weak pixels
    let mut queue = Vec::new();
    for y in 0..hu {
        for x in 0..wu {
            if classified[y * wu + x] == STRONG {
                out[y * wu + x] = 255;
                queue.push((x, y));
            }
        }
    }

    while let Some((x, y)) = queue.pop() {
        let x = x as isize;
        let y = y as isize;
        for dy in -1isize..=1 {
            for dx in -1isize..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                let nx = x + dx;
                let ny = y + dy;
                if nx < 0 || ny < 0 || nx >= w as isize || ny >= h as isize {
                    continue;
                }
                let idx = ny as usize * wu + nx as usize;
                if classified[idx] == WEAK && out[idx] == 0 {
                    out[idx] = 255;
                    queue.push((nx as usize, ny as usize));
                }
            }
        }
    }

    out
}

#[cfg(test)]
#[path = "edge_tests.rs"]
mod tests;
