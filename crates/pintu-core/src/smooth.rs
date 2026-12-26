use crate::color::Lab;

pub fn smooth(source: &[Lab], width: usize, height: usize, blur: f32, range: f32) -> Vec<Lab> {
    const ROUNDS: usize = 5;
    let taps = disc(blur);
    let sharpness = 1.0 / (range * range);
    let source = Planes::of(source, width, (blur * 3.0).ceil() as usize);
    let mut guide = gaussian(&source, height, blur);
    for round in 0..ROUNDS {
        let from = if round < 3 { &source } else { &guide };
        guide = source.redraw(height, |y, sum| {
            sum.add(from.row(y, 0), 1.0);
            let middle = guide.row(y, 0);
            for &(dx, dy, weight) in &taps {
                let near = y.saturating_add_signed(dy).min(height - 1);
                let guide = guide.row(near, dx);
                sum.add_alike(from.row(near, dx), guide, middle, weight, sharpness);
            }
        });
    }
    guide.pixels(height)
}

fn disc(blur: f32) -> Vec<(isize, isize, f32)> {
    let mut taps = Vec::new();
    for ring in 1..=4 {
        let radius = blur * 0.75 * ring as f32;
        let weight = (-(radius * radius) / (4.4 * blur * blur)).exp();
        for k in 0..ring * 6 {
            let turn = (k as f32 + ring as f32 * 0.37) / (ring * 6) as f32;
            let (sin, cos) = (turn * std::f32::consts::TAU).sin_cos();
            taps.push((
                (cos * radius).round() as isize,
                (sin * radius).round() as isize,
                weight,
            ));
        }
    }
    taps
}

fn gaussian(source: &Planes, height: usize, sigma: f32) -> Planes {
    let reach = (sigma * 2.5).ceil() as isize;
    let weight = |i: isize| (-(i * i) as f32 / (2.0 * sigma * sigma)).exp();
    let across = source.redraw(height, |y, sum| {
        for offset in -reach..=reach {
            sum.add(source.row(y, offset), weight(offset));
        }
    });
    across.redraw(height, |y, sum| {
        for offset in -reach..=reach {
            let near = y.saturating_add_signed(offset).min(height - 1);
            sum.add(across.row(near, 0), weight(offset));
        }
    })
}

type Row<'a> = [&'a [f32]; 3];

struct Planes {
    width: usize,
    margin: usize,
    data: [Vec<f32>; 3],
}

impl Planes {
    fn of(pixels: &[Lab], width: usize, margin: usize) -> Planes {
        let mut planes = Planes {
            width,
            margin,
            data: Default::default(),
        };
        for row in pixels.chunks(width) {
            planes.push([0, 1, 2].map(|c| row.iter().map(move |p| p[c])));
        }
        planes
    }

    fn push(&mut self, row: [impl ExactSizeIterator<Item = f32>; 3]) {
        for (plane, row) in self.data.iter_mut().zip(row) {
            let start = plane.len() + self.margin;
            plane.resize(start, 0.0);
            plane.extend(row);
            let (first, last) = (plane[start], plane[plane.len() - 1]);
            plane[start - self.margin..start].fill(first);
            plane.resize(plane.len() + self.margin, last);
        }
    }

    fn row(&self, y: usize, shift: isize) -> Row<'_> {
        let start = y * (self.width + 2 * self.margin) + self.margin;
        let start = start.saturating_add_signed(shift);
        self.data
            .each_ref()
            .map(|plane| &plane[start..start + self.width])
    }

    fn redraw(&self, height: usize, gather: impl Fn(usize, &mut Sum)) -> Planes {
        let mut planes = Planes {
            data: Default::default(),
            ..*self
        };
        for y in 0..height {
            let mut sum = Sum {
                data: [0; 3].map(|_| vec![0.0; self.width]),
                total: vec![0.0; self.width],
            };
            gather(y, &mut sum);
            let total = &sum.total;
            planes.push(
                sum.data
                    .each_ref()
                    .map(|sums| sums.iter().zip(total).map(|(v, t)| v / t)),
            );
        }
        planes
    }

    fn pixels(&self, height: usize) -> Vec<Lab> {
        let rows = (0..height).map(|y| self.row(y, 0));
        rows.flat_map(|row| (0..self.width).map(move |x| row.map(|plane| plane[x])))
            .collect()
    }
}

struct Sum {
    data: [Vec<f32>; 3],
    total: Vec<f32>,
}

impl Sum {
    fn add(&mut self, from: Row, weight: f32) {
        for (sums, from) in self.data.iter_mut().zip(from) {
            for (sum, value) in sums.iter_mut().zip(from) {
                *sum += value * weight;
            }
        }
        self.total.iter_mut().for_each(|total| *total += weight);
    }

    fn add_alike(&mut self, from: Row, guide: Row, middle: Row, weight: f32, sharpness: f32) {
        let width = self.total.len();
        let [sum0, sum1, sum2] = self.data.each_mut().map(|row| &mut row[..width]);
        let [from0, from1, from2] = from.map(|row| &row[..width]);
        let [guide0, guide1, guide2] = guide.map(|row| &row[..width]);
        let [middle0, middle1, middle2] = middle.map(|row| &row[..width]);
        for x in 0..width {
            let gap0 = guide0[x] - middle0[x];
            let gap1 = guide1[x] - middle1[x];
            let gap2 = guide2[x] - middle2[x];
            let near = 1.0 + (gap0 * gap0 + gap1 * gap1 + gap2 * gap2) * sharpness;
            let weight = weight / (near * near * near);
            sum0[x] += from0[x] * weight;
            sum1[x] += from1[x] * weight;
            sum2[x] += from2[x] * weight;
            self.total[x] += weight;
        }
    }
}
