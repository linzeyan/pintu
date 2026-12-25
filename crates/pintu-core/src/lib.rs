mod areas;
mod canvas;
mod color;
mod coloring;
mod outline;
mod puzzle;

use canvas::Mask;
use coloring::LineArt;
use wasm_bindgen::prelude::*;

const PREVIEW: usize = 1600;

#[wasm_bindgen]
#[derive(Clone)]
pub struct Picture {
    width: usize,
    height: usize,
    rgba: Vec<u8>,
}

#[wasm_bindgen]
impl Picture {
    #[wasm_bindgen(getter)]
    pub fn width(&self) -> usize {
        self.width
    }

    #[wasm_bindgen(getter)]
    pub fn height(&self) -> usize {
        self.height
    }

    pub fn into_rgba(self) -> Vec<u8> {
        self.rgba
    }
}

impl Picture {
    fn long_side(&self) -> usize {
        self.width.max(self.height)
    }

    fn shrink(&self, long_side: usize) -> Picture {
        let (width, height) = fit(self.width, self.height, long_side);
        let mut rgba = Vec::with_capacity(width * height * 4);
        canvas::average(self, width, height, |sum, count| {
            rgba.extend(sum.map(|v| (v / count + 0.5) as u8));
            rgba.push(255);
        });
        Picture {
            width,
            height,
            rgba,
        }
    }
}

fn fit(width: usize, height: usize, long_side: usize) -> (usize, usize) {
    let scale = long_side as f32 / width.max(height) as f32;
    let side = |v: usize| ((v as f32 * scale).round() as usize).max(1);
    (side(width), side(height))
}

#[wasm_bindgen]
pub struct Studio {
    photo: Picture,
    preview: Option<Picture>,
    art: [Option<LineArt>; 3],
}

#[wasm_bindgen]
impl Studio {
    #[wasm_bindgen(constructor)]
    pub fn new(width: usize, height: usize, rgba: Vec<u8>) -> Studio {
        assert_eq!(rgba.len(), width * height * 4);
        let photo = Picture {
            width,
            height,
            rgba,
        };
        let preview = (photo.long_side() > PREVIEW).then(|| photo.shrink(PREVIEW));
        Studio {
            photo,
            preview,
            art: [None, None, None],
        }
    }

    pub fn coloring(&mut self, detail: usize, line: usize, long_side: usize) -> Picture {
        let source = self.preview.as_ref().unwrap_or(&self.photo);
        self.art[detail]
            .get_or_insert_with(|| LineArt::of(source, detail))
            .draw(line, long_side)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn puzzle(
        &self,
        pieces: usize,
        wobble: f32,
        depth: f32,
        line: usize,
        color: u32,
        seed: u32,
        full: bool,
    ) -> Picture {
        let source = match &self.preview {
            Some(preview) if !full => preview,
            _ => &self.photo,
        };
        let cuts = puzzle::cut(source.width, source.height, pieces, wobble, seed);
        puzzle::draw(source, &cuts, depth, line, color)
    }

    pub fn grid(&self, pieces: usize) -> Vec<usize> {
        let (cols, rows) = puzzle::grid(self.photo.width, self.photo.height, pieces);
        vec![cols, rows]
    }
}

#[cfg(test)]
mod coloring_tests;
#[cfg(test)]
mod puzzle_tests;
#[cfg(test)]
mod testing;
