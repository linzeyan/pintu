use crate::Picture;
use std::ops::Range;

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

#[derive(Clone, Copy)]
pub struct Strip {
    pub width: usize,
    pub top: usize,
    pub rows: usize,
}

impl Strip {
    pub fn pixels(&self) -> usize {
        self.width * self.rows
    }
}

pub struct Mask {
    pub strip: Strip,
    pub ink: Vec<u8>,
}

impl Mask {
    pub fn new(strip: Strip) -> Mask {
        Mask {
            strip,
            ink: vec![0; strip.pixels()],
        }
    }

    pub fn stroke(&mut self, path: &[Point], radius: f32) {
        let reach = radius + 0.5;
        for pair in path.windows(2) {
            near_segment(self.strip, pair[0], pair[1], reach, |row, near| {
                for (x, ink) in self.ink[row].iter_mut().enumerate() {
                    let cover = ((reach - near.at(x).0).clamp(0.0, 1.0) * 255.0) as u8;
                    *ink = cover.max(*ink);
                }
            });
        }
    }
}

pub struct Near {
    from: Point,
    along: Point,
    scale: f32,
}

impl Near {
    #[inline(always)]
    pub fn at(&self, x: usize) -> (f32, Point) {
        let (px, py) = (x as f32 + self.from.0, self.from.1);
        let t = ((px * self.along.0 + py * self.along.1) * self.scale).clamp(0.0, 1.0);
        let away = (px - t * self.along.0, py - t * self.along.1);
        ((away.0 * away.0 + away.1 * away.1).sqrt(), away)
    }
}

pub fn near_segment(
    strip: Strip,
    a: Point,
    b: Point,
    reach: f32,
    mut visit: impl FnMut(Range<usize>, Near),
) {
    let range = |p: f32, q: f32, start: usize, end: usize| {
        let low = (p.min(q) - reach).max(0.0) as usize;
        let high = (p.max(q) + reach).ceil().max(0.0) as usize;
        low.max(start)..high.min(end)
    };
    let along = (b.0 - a.0, b.1 - a.1);
    let columns = range(a.0, b.0, 0, strip.width);
    if columns.is_empty() {
        return;
    }
    for y in range(a.1, b.1, strip.top, strip.top + strip.rows) {
        let start = (y - strip.top) * strip.width;
        let near = Near {
            from: (columns.start as f32 + 0.5 - a.0, y as f32 + 0.5 - a.1),
            along,
            scale: 1.0 / (along.0 * along.0 + along.1 * along.1).max(1e-6),
        };
        visit(start + columns.start..start + columns.end, near);
    }
}
