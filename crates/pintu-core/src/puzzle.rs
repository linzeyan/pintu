use crate::canvas::{LINE_WIDTHS, Point, Strip, near_segment};
use crate::{Mask, Picture};

pub struct Cuts {
    pub paths: Vec<Vec<Point>>,
    pub cell: f32,
}

pub fn grid(width: usize, height: usize, pieces: usize) -> (usize, usize) {
    let (width, height, pieces) = (width as f32, height as f32, pieces as f32);
    let misfit = |cols: usize, rows: usize| {
        let stretch = (width / cols as f32) / (height / rows as f32);
        stretch.ln().abs() + (cols as f32 * rows as f32 / pieces).ln().abs()
    };
    let most = pieces as usize + 1;
    (1..=most)
        .map(|cols| (cols, ((pieces / cols as f32).round() as usize).max(1)))
        .min_by(|a, b| misfit(a.0, a.1).total_cmp(&misfit(b.0, b.1)))
        .unwrap_or((1, 1))
}

pub fn cut(width: usize, height: usize, pieces: usize, wobble: f32, seed: u32) -> Cuts {
    let (cols, rows) = grid(width, height, pieces);
    let (w, h) = (width as f32, height as f32);
    let (cw, ch) = (w / cols as f32, h / rows as f32);
    let mut dice = Dice(seed);
    let mut paths = vec![vec![(0.0, 0.0), (w, 0.0), (w, h), (0.0, h), (0.0, 0.0)]];
    for row in 1..rows {
        let y = row as f32 * ch;
        let line = knobs(cols, wobble, &mut dice);
        paths.push(line.iter().map(|p| (p.0 * cw, y + p.1 * cw)).collect());
    }
    for col in 1..cols {
        let x = col as f32 * cw;
        let line = knobs(rows, wobble, &mut dice);
        paths.push(line.iter().map(|p| (x + p.1 * ch, p.0 * ch)).collect());
    }
    Cuts {
        paths,
        cell: cw.min(ch),
    }
}

pub fn knobs(count: usize, wobble: f32, dice: &mut Dice) -> Vec<Point> {
    const T: f32 = 0.1;
    const SMOOTH: usize = 14;
    let mut line = vec![(0.0, 0.0)];
    let mut lean = dice.spread(wobble);
    for i in 0..count {
        let side = if dice.spread(1.0) < 0.0 { -1.0 } else { 1.0 };
        let [shift, height, twist, end] = [0; 4].map(|_| dice.spread(wobble));
        let at = |x: f32, y: f32| (i as f32 + x, side * y);
        let start = line[line.len() - 1];
        let curves = [
            [
                (i as f32 + 0.2, lean),
                at(0.5 + shift + twist, height - T),
                at(0.5 - T + shift, height + T),
            ],
            [
                at(0.5 - 2.0 * T + shift - twist, height + 3.0 * T),
                at(0.5 + 2.0 * T + shift - twist, height + 3.0 * T),
                at(0.5 + T + shift, height + T),
            ],
            [
                at(0.5 + shift + twist, height - T),
                (i as f32 + 0.8, end),
                (i as f32 + 1.0, 0.0),
            ],
        ];
        let mut from = start;
        for [a, b, to] in curves {
            line.extend((1..=SMOOTH).map(|k| bezier(from, a, b, to, k as f32 / SMOOTH as f32)));
            from = to;
        }
        lean = -end;
    }
    line
}

fn bezier(a: Point, b: Point, c: Point, d: Point, t: f32) -> Point {
    let s = 1.0 - t;
    let mix = |a: f32, b: f32, c: f32, d: f32| {
        s * s * s * a + 3.0 * s * s * t * b + 3.0 * s * t * t * c + t * t * t * d
    };
    (mix(a.0, b.0, c.0, d.0), mix(a.1, b.1, c.1, d.1))
}

pub struct Style {
    pub depth: f32,
    pub line: usize,
    pub color: u32,
}

pub fn draw(photo: &Picture, cuts: &Cuts, style: &Style, strip: Strip) -> Vec<u8> {
    let bevel = cuts.cell * 0.09;
    let mut nearest = vec![bevel; strip.pixels()];
    let mut light = vec![0f32; strip.pixels()];
    let mut mask = Mask::new(strip);
    let radius = photo.long_side() as f32 * LINE_WIDTHS[style.line] / 2.0;
    for path in &cuts.paths {
        for pair in path.windows(2) {
            near_segment(strip, pair[0], pair[1], bevel, |row, near| {
                let light = &mut light[row.clone()];
                for (x, (light, nearest)) in light.iter_mut().zip(&mut nearest[row]).enumerate() {
                    let (distance, away) = near.at(x);
                    let facing = (away.0 + away.1) / distance.max(0.5) * 0.7;
                    let fade = 1.0 - distance / bevel;
                    let closer = distance < *nearest;
                    *light = if closer { facing * fade * fade } else { *light };
                    *nearest = if closer { distance } else { *nearest };
                }
            });
        }
        mask.stroke(path, radius);
    }
    let ink = [style.color >> 16, style.color >> 8, style.color].map(|v| f32::from(v as u8));
    let from = strip.top * strip.width * 4;
    let mut rgba = photo.rgba[from..from + strip.pixels() * 4].to_vec();
    for (i, pixel) in rgba.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let glow = light[i] * style.depth;
        let cover = f32::from(mask.ink[i]) / 255.0;
        for (value, ink) in pixel.iter_mut().zip(ink) {
            let v = f32::from(*value);
            let lit = if glow > 0.0 {
                v + (255.0 - v) * glow
            } else {
                v * (1.0 + glow)
            };
            *value = (lit + (ink - lit) * cover + 0.5) as u8;
        }
    }
    rgba
}

pub struct Dice(pub u32);

impl Dice {
    pub fn spread(&mut self, reach: f32) -> f32 {
        self.0 = self.0.wrapping_add(0x9e37_79b9);
        let mut z = self.0;
        z = (z ^ (z >> 16)).wrapping_mul(0x21f0_aaad);
        z = (z ^ (z >> 15)).wrapping_mul(0x735a_2d97);
        let unit = (z ^ (z >> 15)) as f32 / u32::MAX as f32;
        (unit * 2.0 - 1.0) * reach
    }
}
