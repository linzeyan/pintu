use crate::Picture;

pub type Point = (f32, f32);

pub const LINE_WIDTHS: [f32; 3] = [0.0016, 0.0028, 0.0048];

pub fn average(
    picture: &Picture,
    width: usize,
    height: usize,
    mut emit: impl FnMut([f32; 3], f32),
) {
    let span = |i: usize, from: usize, to: usize| {
        let start = i * from / to;
        start..((i + 1) * from).div_ceil(to).clamp(start + 1, from)
    };
    for y in 0..height {
        for x in 0..width {
            let mut sum = [0f32; 3];
            let mut count = 0.0;
            for sy in span(y, picture.height, height) {
                for sx in span(x, picture.width, width) {
                    let at = (sy * picture.width + sx) * 4;
                    for (c, total) in sum.iter_mut().enumerate() {
                        *total += f32::from(picture.rgba[at + c]);
                    }
                    count += 1.0;
                }
            }
            emit(sum, count);
        }
    }
}

pub struct Mask {
    pub width: usize,
    pub height: usize,
    pub ink: Vec<u8>,
}

impl Mask {
    pub fn new(width: usize, height: usize) -> Mask {
        Mask {
            width,
            height,
            ink: vec![0; width * height],
        }
    }

    pub fn stroke(&mut self, path: &[Point], radius: f32) {
        for pair in path.windows(2) {
            let ink = &mut self.ink;
            near_segment(
                self.width,
                self.height,
                pair[0],
                pair[1],
                radius + 0.5,
                |i, distance, _| {
                    let cover = ((radius + 0.5 - distance).clamp(0.0, 1.0) * 255.0) as u8;
                    ink[i] = ink[i].max(cover);
                },
            );
        }
    }
}

pub fn near_segment(
    width: usize,
    height: usize,
    a: Point,
    b: Point,
    reach: f32,
    mut visit: impl FnMut(usize, f32, Point),
) {
    let range = |p: f32, q: f32, size: usize| {
        let low = (p.min(q) - reach).max(0.0) as usize;
        let high = (p.max(q) + reach).ceil().max(0.0) as usize;
        low..high.min(size)
    };
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let length2 = (dx * dx + dy * dy).max(1e-6);
    for y in range(a.1, b.1, height) {
        for x in range(a.0, b.0, width) {
            let (px, py) = (x as f32 + 0.5 - a.0, y as f32 + 0.5 - a.1);
            let t = ((px * dx + py * dy) / length2).clamp(0.0, 1.0);
            let away = (px - t * dx, py - t * dy);
            let distance = away.0.hypot(away.1);
            if distance < reach {
                visit(y * width + x, distance, away);
            }
        }
    }
}
