use crate::color::{Lab, gap, gap2};
use std::cmp::{Ordering, Reverse};
use std::collections::{BTreeMap, BinaryHeap};

pub struct Areas {
    pub width: usize,
    pub height: usize,
    pub labels: Vec<u32>,
    pub count: usize,
}

pub struct Merge {
    pub worth: f32,
    pub smallest: f32,
    pub most: usize,
    pub vote: usize,
}

const CRUMB: usize = 24;

impl Areas {
    pub fn of(lab: &[Lab], width: usize, height: usize, merge: &Merge) -> Areas {
        let mut areas = Areas {
            width,
            height,
            labels: flat_patches(lab, width, height),
            count: 0,
        };
        areas.merge(lab, merge);
        for _ in 0..10 {
            areas.settle(lab, merge.vote);
        }
        while areas.renumber() {}
        areas
    }

    pub fn neighbours(&self, i: usize) -> impl Iterator<Item = usize> + use<> {
        let (x, y) = (i % self.width, i / self.width);
        [
            (x > 0).then(|| i - 1),
            (x + 1 < self.width).then(|| i + 1),
            (y > 0).then(|| i - self.width),
            (y + 1 < self.height).then(|| i + self.width),
        ]
        .into_iter()
        .flatten()
    }

    fn merge(&mut self, lab: &[Lab], rules: &Merge) {
        let (mut regions, mut parent) = self.regions(lab);
        let mut alive = regions.len();
        let mut heap: BinaryHeap<Reverse<(Cost, u32, u32)>> = (0..regions.len() as u32)
            .flat_map(|a| {
                let borders = regions[a as usize].borders.keys();
                borders.filter(move |&&b| b > a).map(move |&b| (a, b))
            })
            .map(|(a, b)| Reverse((Cost(price(&regions, a, b, rules)), a, b)))
            .collect();
        while let Some(Reverse((Cost(cost), a, b))) = heap.pop() {
            let (a, b) = (root(&mut parent, a), root(&mut parent, b));
            if a == b {
                continue;
            }
            let now = price(&regions, a, b, rules);
            if now > cost * 1.01 {
                heap.push(Reverse((Cost(now), a, b)));
                continue;
            }
            if cost > rules.worth && alive <= rules.most {
                break;
            }
            alive -= 1;
            let borders = |r: u32| regions[r as usize].borders.len();
            let (keep, gone) = if borders(a) >= borders(b) {
                (a, b)
            } else {
                (b, a)
            };
            parent[gone as usize] = keep;
            absorb(&mut regions, keep, gone);
        }
        for label in &mut self.labels {
            *label = root(&mut parent, *label);
        }
    }

    fn regions(&mut self, lab: &[Lab]) -> (Vec<Region>, Vec<u32>) {
        const REACH: usize = 5;
        let (width, height) = (self.width, self.height);
        let mut ids = BTreeMap::new();
        for label in &mut self.labels {
            let next = ids.len() as u32;
            *label = *ids.entry(*label).or_insert(next);
        }
        let mut regions: Vec<Region> = ids.iter().map(|_| Region::default()).collect();
        for (&label, color) in self.labels.iter().zip(lab) {
            let region = &mut regions[label as usize];
            region.size += 1.0;
            for (sum, value) in region.sum.iter_mut().zip(color) {
                *sum += value;
            }
        }
        let mut touch = |i: usize, j: usize, before: usize, after: usize| {
            let (a, b) = (self.labels[i], self.labels[j]);
            if a == b {
                return;
            }
            let contrast = gap(lab[before], lab[after]);
            for (from, to) in [(a, b), (b, a)] {
                let region = &mut regions[from as usize];
                region.edge += 1.0;
                region.borders.entry(to).or_default().add(1.0, contrast);
            }
        };
        for y in 0..height {
            for x in 0..width {
                let i = y * width + x;
                if x + 1 < width {
                    let before = i - x.min(REACH - 1);
                    touch(i, i + 1, before, i + REACH.min(width - 1 - x));
                }
                if y + 1 < height {
                    let before = i - y.min(REACH - 1) * width;
                    touch(i, i + width, before, i + REACH.min(height - 1 - y) * width);
                }
            }
        }
        let parent = (0..regions.len() as u32).collect();
        (regions, parent)
    }

    fn settle(&mut self, lab: &[Lab], reach: usize) {
        const COLOR_WEIGHT: f32 = 60.0;
        let before = self.labels.clone();
        let mut votes: Vec<(u32, f32, Lab)> = Vec::new();
        for i in 0..before.len() {
            if self.neighbours(i).all(|j| before[j] == before[i]) {
                continue;
            }
            let (x, y) = (i % self.width, i / self.width);
            votes.clear();
            let mut total = 0.0;
            for sy in y.saturating_sub(reach)..=(y + reach).min(self.height - 1) {
                for sx in x.saturating_sub(reach)..=(x + reach).min(self.width - 1) {
                    let j = sy * self.width + sx;
                    let known = votes.iter().position(|vote| vote.0 == before[j]);
                    let at = known.unwrap_or_else(|| {
                        votes.push((before[j], 0.0, [0.0; 3]));
                        votes.len() - 1
                    });
                    votes[at].1 += 1.0;
                    for (sum, value) in votes[at].2.iter_mut().zip(lab[j]) {
                        *sum += value;
                    }
                    total += 1.0;
                }
            }
            let score = |(_, count, sum): &(u32, f32, Lab)| {
                count / total - COLOR_WEIGHT * gap2(sum.map(|v| v / count), lab[i])
            };
            let best = votes.iter().max_by(|a, b| score(a).total_cmp(&score(b)));
            self.labels[i] = best.expect("a pixel votes for itself").0;
        }
    }

    fn renumber(&mut self) -> bool {
        const UNSEEN: u32 = u32::MAX;
        let mut labels = vec![UNSEEN; self.labels.len()];
        let mut parts: Vec<Vec<usize>> = Vec::new();
        for start in 0..labels.len() {
            if labels[start] != UNSEEN {
                continue;
            }
            let id = parts.len() as u32;
            labels[start] = id;
            let mut part = vec![start];
            let mut next = 0;
            while next < part.len() {
                for j in self.neighbours(part[next]) {
                    if labels[j] == UNSEEN && self.labels[j] == self.labels[start] {
                        labels[j] = id;
                        part.push(j);
                    }
                }
                next += 1;
            }
            parts.push(part);
        }
        let mut changed = false;
        for part in parts.iter().filter(|part| part.len() < CRUMB) {
            let own = labels[part[0]];
            let mut touching: BTreeMap<u32, usize> = BTreeMap::new();
            for j in part.iter().flat_map(|&i| self.neighbours(i)) {
                if labels[j] != own {
                    *touching.entry(labels[j]).or_default() += 1;
                }
            }
            if let Some((&into, _)) = touching.iter().max_by_key(|(_, count)| **count) {
                part.iter().for_each(|&i| labels[i] = into);
                changed = true;
            }
        }
        self.labels = labels;
        self.count = parts.len();
        changed
    }
}

#[derive(Clone, Copy, Default)]
struct Border {
    length: f32,
    contrast: f32,
}

impl Border {
    fn add(&mut self, length: f32, contrast: f32) {
        self.length += length;
        self.contrast += contrast;
    }
}

#[derive(Default)]
struct Region {
    size: f32,
    edge: f32,
    sum: Lab,
    borders: BTreeMap<u32, Border>,
}

impl Region {
    fn mean(&self) -> Lab {
        self.sum.map(|v| v / self.size)
    }

    fn is_fringe(&self, regions: &[Region]) -> bool {
        const HALF_WIDTH: f32 = 4.2;
        const SAME: f32 = 0.18;
        if self.size > self.edge * HALF_WIDTH {
            return false;
        }
        let mut around = [0.0; 3];
        let mut length = 0.0;
        for (&next, border) in &self.borders {
            let mean = regions[next as usize].mean();
            for (sum, value) in around.iter_mut().zip(mean) {
                *sum += value * border.length;
            }
            length += border.length;
        }
        gap(around.map(|v| v / length), self.mean()) < SAME
    }
}

fn price(regions: &[Region], a: u32, b: u32, rules: &Merge) -> f32 {
    const FAINT: f32 = 0.036;
    let border = regions[a as usize].borders[&b];
    let (a, b) = (&regions[a as usize], &regions[b as usize]);
    let along = (border.contrast / border.length - FAINT).max(0.0) * 1.8;
    let step = gap(a.mean(), b.mean()).min(along);
    let small = a.size.min(b.size);
    let cost = a.size * b.size / (a.size + b.size) * (step * step + 1e-6)
        / border.length.max(small.sqrt());
    if small < rules.smallest {
        cost * 1e-3
    } else if a.is_fringe(regions) || b.is_fringe(regions) {
        cost * 0.02
    } else {
        cost
    }
}

fn absorb(regions: &mut [Region], keep: u32, gone: u32) {
    let old = std::mem::take(&mut regions[gone as usize]);
    for (&next, border) in &old.borders {
        regions[next as usize].borders.remove(&gone);
        if next == keep {
            continue;
        }
        for (from, to) in [(keep, next), (next, keep)] {
            let borders = &mut regions[from as usize].borders;
            let known = borders.entry(to).or_default();
            known.add(border.length, border.contrast);
        }
    }
    let region = &mut regions[keep as usize];
    region.size += old.size;
    region.edge += old.edge - 2.0 * old.borders[&keep].length;
    for (sum, value) in region.sum.iter_mut().zip(old.sum) {
        *sum += value;
    }
}

fn flat_patches(lab: &[Lab], width: usize, height: usize) -> Vec<u32> {
    const LOOSENESS: f32 = 0.12;
    let mut steps: Vec<(f32, u32, u32)> = Vec::with_capacity(lab.len() * 2);
    for i in 0..lab.len() {
        if i % width + 1 < width {
            steps.push((gap2(lab[i], lab[i + 1]), i as u32, i as u32 + 1));
        }
        if i / width + 1 < height {
            steps.push((gap2(lab[i], lab[i + width]), i as u32, (i + width) as u32));
        }
    }
    steps.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut parent: Vec<u32> = (0..lab.len() as u32).collect();
    let mut limit = vec![LOOSENESS; lab.len()];
    let mut size = vec![1u32; lab.len()];
    for (step2, a, b) in steps {
        let (a, b) = (root(&mut parent, a), root(&mut parent, b));
        let step = step2.sqrt();
        if a != b && step <= limit[a as usize].min(limit[b as usize]) {
            parent[b as usize] = a;
            size[a as usize] += size[b as usize];
            limit[a as usize] = step + LOOSENESS / size[a as usize] as f32;
        }
    }
    (0..lab.len() as u32)
        .map(|i| root(&mut parent, i))
        .collect()
}

fn root(parent: &mut [u32], mut i: u32) -> u32 {
    while parent[i as usize] != i {
        parent[i as usize] = parent[parent[i as usize] as usize];
        i = parent[i as usize];
    }
    i
}

#[derive(PartialEq)]
struct Cost(f32);

impl Eq for Cost {}

impl PartialOrd for Cost {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Cost {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.total_cmp(&other.0)
    }
}
