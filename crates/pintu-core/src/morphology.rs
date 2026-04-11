/// Binary dilation with a 3×3 square structuring element.
/// Input/output: u8 buffers (0 or 255).
pub fn dilate(buf: &[u8], w: u32, h: u32, passes: u8) -> Vec<u8> {
    let mut current = buf.to_vec();
    for _ in 0..passes {
        current = dilate_once(&current, w, h);
    }
    current
}

fn dilate_once(buf: &[u8], w: u32, h: u32) -> Vec<u8> {
    let (wu, hu) = (w as usize, h as usize);
    let mut out = vec![0u8; wu * hu];
    for y in 0..hu {
        for x in 0..wu {
            let mut hit = false;
            'outer: for dy in -1isize..=1 {
                for dx in -1isize..=1 {
                    let nx = x as isize + dx;
                    let ny = y as isize + dy;
                    if nx >= 0
                        && ny >= 0
                        && nx < wu as isize
                        && ny < hu as isize
                        && buf[ny as usize * wu + nx as usize] > 0
                    {
                        hit = true;
                        break 'outer;
                    }
                }
            }
            out[y * wu + x] = if hit { 255 } else { 0 };
        }
    }
    out
}

#[cfg(test)]
#[path = "morphology_tests.rs"]
mod tests;
