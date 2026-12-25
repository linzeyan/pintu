use crate::areas::Areas;
use crate::canvas::Point;

const OUTSIDE: u32 = u32::MAX;

struct Cracks {
    columns: usize,
    rows: usize,
    right: Vec<bool>,
    down: Vec<bool>,
}

struct Step {
    to: usize,
    crack: usize,
}

impl Cracks {
    fn of(areas: &Areas) -> Cracks {
        let (columns, rows) = (areas.width + 1, areas.height + 1);
        let label = |x: usize, y: usize| {
            let inside = (1..columns).contains(&x) && (1..rows).contains(&y);
            inside.then(|| areas.labels[(y - 1) * areas.width + x - 1])
        };
        let label = |x, y| label(x, y).unwrap_or(OUTSIDE);
        let mut right = Vec::with_capacity(columns * rows);
        let mut down = Vec::with_capacity(columns * rows);
        for y in 0..rows {
            for x in 0..columns {
                right.push(label(x + 1, y) != label(x + 1, y + 1));
                down.push(label(x, y + 1) != label(x + 1, y + 1));
            }
        }
        Cracks {
            columns,
            rows,
            right,
            down,
        }
    }

    fn steps(&self, from: usize) -> impl Iterator<Item = Step> + use<> {
        let (x, y) = (from % self.columns, from / self.columns);
        let step = |open: bool, to: usize, crack: usize| open.then_some(Step { to, crack });
        let (left, up) = (from.wrapping_sub(1), from.wrapping_sub(self.columns));
        [
            step(self.right[from], from + 1, from * 2),
            step(self.down[from], from + self.columns, from * 2 + 1),
            step(x > 0 && self.right[left], left, left.wrapping_mul(2)),
            step(
                y > 0 && self.down[up],
                up,
                up.wrapping_mul(2).wrapping_add(1),
            ),
        ]
        .into_iter()
        .flatten()
    }

    fn is_junction(&self, at: usize) -> bool {
        let (x, y) = (at % self.columns, at / self.columns);
        let corner = (x == 0 || x + 1 == self.columns) && (y == 0 || y + 1 == self.rows);
        corner || !matches!(self.steps(at).count(), 0 | 2)
    }

    fn point(&self, at: usize) -> Point {
        ((at % self.columns) as f32, (at / self.columns) as f32)
    }
}

pub fn trace(areas: &Areas, ease: f32) -> Vec<Vec<Point>> {
    let cracks = Cracks::of(areas);
    let spots = cracks.columns * cracks.rows;
    let mut used = vec![false; spots * 2];
    let mut curves = Vec::new();
    for loops in [false, true] {
        for start in 0..spots {
            if !loops && !cracks.is_junction(start) {
                continue;
            }
            for first in cracks.steps(start) {
                if used[first.crack] {
                    continue;
                }
                used[first.crack] = true;
                let mut path = vec![cracks.point(start), cracks.point(first.to)];
                let mut at = first.to;
                while at != start && !cracks.is_junction(at) {
                    let Some(next) = cracks.steps(at).find(|step| !used[step.crack]) else {
                        break;
                    };
                    used[next.crack] = true;
                    path.push(cracks.point(next.to));
                    at = next.to;
                }
                curves.push(eased(&path, ease));
            }
        }
    }
    curves
}

fn eased(path: &[Point], sigma: f32) -> Vec<Point> {
    let last = path.len() - 1;
    let closed = path[0] == path[last];
    let full = (sigma * 2.6) as usize;
    let mut out: Vec<Point> = (0..=last)
        .map(|i| {
            let reach = if closed {
                full
            } else {
                full.min(i).min(last - i)
            } as isize;
            let (mut x, mut y, mut total) = (0.0, 0.0, 0.0);
            for offset in -reach..=reach {
                let j =
                    (i as isize + offset).rem_euclid(if closed { last } else { last + 1 } as isize);
                let weight = (-(offset * offset) as f32 / (2.0 * sigma * sigma)).exp();
                x += path[j as usize].0 * weight;
                y += path[j as usize].1 * weight;
                total += weight;
            }
            (x / total, y / total)
        })
        .collect();
    if closed {
        out[last] = out[0];
    }
    out
}
