use crate::{Picture, Sheet};

pub fn paint(width: usize, height: usize, mut color: impl FnMut(f32, f32) -> [u8; 3]) -> Picture {
    let mut rgba = Vec::with_capacity(width * height * 4);
    for y in 0..height {
        for x in 0..width {
            rgba.extend(color(x as f32 + 0.5, y as f32 + 0.5));
            rgba.push(255);
        }
    }
    Picture {
        width,
        height,
        rgba,
    }
}

pub fn pixel(picture: &Picture, x: usize, y: usize) -> [u8; 3] {
    let at = (y * picture.width + x) * 4;
    [picture.rgba[at], picture.rgba[at + 1], picture.rgba[at + 2]]
}

pub fn white_areas(page: &Picture) -> usize {
    let mut open: Vec<bool> = page.rgba.chunks(4).map(|p| p[0] > 200).collect();
    let mut areas = 0;
    for start in 0..open.len() {
        if !open[start] {
            continue;
        }
        areas += 1;
        let mut queue = vec![start];
        open[start] = false;
        while let Some(i) = queue.pop() {
            let (x, y) = (i % page.width, i / page.width);
            let near = [
                (x > 0).then(|| i - 1),
                (x + 1 < page.width).then(|| i + 1),
                (y > 0).then(|| i - page.width),
                (y + 1 < page.height).then(|| i + page.width),
            ];
            for j in near.into_iter().flatten() {
                if std::mem::take(&mut open[j]) {
                    queue.push(j);
                }
            }
        }
    }
    areas
}

pub fn dark_runs(page: &Picture, y: usize) -> usize {
    let dark: Vec<bool> = (0..page.width)
        .map(|x| pixel(page, x, y)[0] < 128)
        .collect();
    usize::from(dark[0]) + dark.windows(2).filter(|pair| !pair[0] && pair[1]).count()
}

pub fn whole(sheet: &Sheet) -> Picture {
    Picture {
        width: sheet.width,
        height: sheet.height,
        rgba: sheet.rgba(0, sheet.height),
    }
}
