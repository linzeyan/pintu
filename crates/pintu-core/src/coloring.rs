use crate::areas::{Areas, Merge};
use crate::canvas::{LINE_WIDTHS, Point, Strip};
use crate::{Mask, Picture, color, fit, outline, smooth};

const WORK: usize = 900;

struct Level {
    blur: f32,
    range: f32,
    ease: f32,
    merge: Merge,
}

const LEVELS: [Level; 3] = [
    Level {
        blur: 3.4,
        range: 0.13,
        ease: 5.0,
        merge: Merge {
            worth: 0.10,
            smallest: 260.0,
            most: 45,
            vote: 4,
        },
    },
    Level {
        blur: 2.6,
        range: 0.11,
        ease: 4.0,
        merge: Merge {
            worth: 0.045,
            smallest: 130.0,
            most: 110,
            vote: 3,
        },
    },
    Level {
        blur: 1.9,
        range: 0.10,
        ease: 3.0,
        merge: Merge {
            worth: 0.020,
            smallest: 70.0,
            most: 220,
            vote: 2,
        },
    },
];

pub struct LineArt {
    areas: Areas,
    curves: Vec<Vec<Point>>,
    solid: Vec<bool>,
}

impl LineArt {
    pub fn of(photo: &Picture, detail: usize) -> LineArt {
        let level = &LEVELS[detail];
        let (width, height) = fit(photo.width, photo.height, WORK);
        let mut lab = color::to_lab(photo, width, height);
        let light: Vec<f32> = lab.iter().map(|p| p[0]).collect();
        color::stretch(&mut lab);
        let lab = smooth::smooth(&lab, width, height, level.blur, level.range);
        let areas = Areas::of(&lab, width, height, &level.merge);
        LineArt {
            curves: outline::trace(&areas, level.ease),
            solid: black_lines(&areas, &light),
            areas,
        }
    }

    pub fn size(&self, long_side: usize) -> (usize, usize) {
        fit(self.areas.width, self.areas.height, long_side)
    }

    pub fn draw(&self, line: usize, long_side: usize, strip: Strip) -> Vec<u8> {
        let (width, height) = self.size(long_side);
        let zoom = long_side as f32 / self.areas.width.max(self.areas.height) as f32;
        let radius = long_side as f32 * LINE_WIDTHS[line] / 2.0;
        let mut mask = Mask::new(strip);
        let along = |v: usize, side: usize| ((v as f32 / zoom) as usize).min(side - 1);
        for (i, ink) in mask.ink.iter_mut().enumerate() {
            let (x, y) = (i % width, strip.top + i / width);
            let at = along(y, self.areas.height) * self.areas.width + along(x, self.areas.width);
            if self.solid[self.areas.labels[at] as usize] {
                *ink = 255;
            }
        }
        let inside = |v: f32, side: usize| v.min(side as f32 - radius).max(radius);
        for curve in &self.curves {
            let path: Vec<Point> = curve
                .iter()
                .map(|&(x, y)| (inside(x * zoom, width), inside(y * zoom, height)))
                .collect();
            mask.stroke(&path, radius);
        }
        let mut rgba = Vec::with_capacity(strip.pixels() * 4);
        for ink in mask.ink {
            let v = 255 - ink;
            rgba.extend([v, v, v, 255]);
        }
        rgba
    }

    #[cfg(test)]
    pub fn count(&self) -> usize {
        self.areas.count
    }
}

fn black_lines(areas: &Areas, light: &[f32]) -> Vec<bool> {
    const FAR: usize = 4;
    #[derive(Clone, Default)]
    struct Tally {
        size: f32,
        light: f32,
        edge: f32,
        lighter: f32,
        around: f32,
    }
    let mut tally = vec![Tally::default(); areas.count];
    for (i, &label) in areas.labels.iter().enumerate() {
        let own = &mut tally[label as usize];
        own.size += 1.0;
        own.light += light[i];
        own.edge += (areas.neighbours(i))
            .filter(|&j| areas.labels[j] != label)
            .count() as f32;
        let (x, y) = (i % areas.width, i / areas.width);
        let far = [
            i - x.min(FAR),
            i + FAR.min(areas.width - 1 - x),
            i - y.min(FAR) * areas.width,
            i + FAR.min(areas.height - 1 - y) * areas.width,
        ];
        for j in far.into_iter().filter(|&j| areas.labels[j] != label) {
            own.around += 1.0;
            own.lighter += f32::from(light[j] - light[i] > 0.2);
        }
    }
    tally
        .iter()
        .map(|t| t.light < t.size * 0.3 && t.size < t.edge * 8.0 && t.lighter > t.around * 0.75)
        .collect()
}
