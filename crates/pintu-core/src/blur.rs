/// Separable Gaussian blur on a f32 grayscale buffer.
/// Boundary handling: clamp (repeat edge pixel).
pub fn gaussian_blur(buf: &[f32], w: u32, h: u32, sigma: f32) -> Vec<f32> {
    let kernel = make_kernel(sigma);
    let r = kernel.len() / 2;
    let tmp = convolve_horizontal(buf, w, h, &kernel, r);
    convolve_vertical(&tmp, w, h, &kernel, r)
}

fn make_kernel(sigma: f32) -> Vec<f32> {
    let r = (3.0 * sigma).ceil() as usize;
    let size = 2 * r + 1;
    let mut k: Vec<f32> = (0..size)
        .map(|i| {
            let x = i as f32 - r as f32;
            (-x * x / (2.0 * sigma * sigma)).exp()
        })
        .collect();
    let sum: f32 = k.iter().sum();
    k.iter_mut().for_each(|v| *v /= sum);
    k
}

fn convolve_horizontal(buf: &[f32], w: u32, h: u32, kernel: &[f32], r: usize) -> Vec<f32> {
    let w = w as usize;
    let h = h as usize;
    let mut out = vec![0.0f32; w * h];
    for y in 0..h {
        for x in 0..w {
            let mut acc = 0.0f32;
            for (ki, &kv) in kernel.iter().enumerate() {
                let sx = (x as isize + ki as isize - r as isize).clamp(0, w as isize - 1) as usize;
                acc += kv * buf[y * w + sx];
            }
            out[y * w + x] = acc;
        }
    }
    out
}

fn convolve_vertical(buf: &[f32], w: u32, h: u32, kernel: &[f32], r: usize) -> Vec<f32> {
    let w = w as usize;
    let h = h as usize;
    let mut out = vec![0.0f32; w * h];
    for y in 0..h {
        for x in 0..w {
            let mut acc = 0.0f32;
            for (ki, &kv) in kernel.iter().enumerate() {
                let sy = (y as isize + ki as isize - r as isize).clamp(0, h as isize - 1) as usize;
                acc += kv * buf[sy * w + x];
            }
            out[y * w + x] = acc;
        }
    }
    out
}

#[cfg(test)]
#[path = "blur_tests.rs"]
mod tests;
