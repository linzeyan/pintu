mod areas;
mod canvas;
mod color;
mod coloring;
mod outline;
mod puzzle;
mod smooth;

use canvas::{Mask, Strip};
use coloring::LineArt;
use puzzle::{Cuts, Style};
use std::rc::Rc;
use wasm_bindgen::prelude::*;

const PREVIEW: usize = 1600;

pub struct Picture {
    width: usize,
    height: usize,
    rgba: Vec<u8>,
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

enum Drawing {
    Page(Rc<LineArt>, usize),
    Puzzle(Rc<Picture>, Cuts, Style),
}

#[wasm_bindgen]
pub struct Sheet {
    width: usize,
    height: usize,
    drawing: Drawing,
}

#[wasm_bindgen]
impl Sheet {
    #[wasm_bindgen(getter)]
    pub fn width(&self) -> usize {
        self.width
    }

    #[wasm_bindgen(getter)]
    pub fn height(&self) -> usize {
        self.height
    }

    pub fn rgba(&self, top: usize, rows: usize) -> Vec<u8> {
        let strip = Strip {
            width: self.width,
            top,
            rows: rows.min(self.height - top),
        };
        match &self.drawing {
            Drawing::Page(art, line) => art.draw(*line, self.width.max(self.height), strip),
            Drawing::Puzzle(photo, cuts, style) => puzzle::draw(photo, cuts, style, strip),
        }
    }
}

#[wasm_bindgen]
pub struct Studio {
    photo: Rc<Picture>,
    preview: Rc<Picture>,
    art: [Option<Rc<LineArt>>; 3],
}

#[wasm_bindgen]
impl Studio {
    #[wasm_bindgen(constructor)]
    pub fn new(width: usize, height: usize, rgba: Vec<u8>) -> Studio {
        assert_eq!(rgba.len(), width * height * 4);
        let photo = Rc::new(Picture {
            width,
            height,
            rgba,
        });
        let preview = if photo.long_side() > PREVIEW {
            Rc::new(photo.shrink(PREVIEW))
        } else {
            photo.clone()
        };
        Studio {
            photo,
            preview,
            art: [None, None, None],
        }
    }

    pub fn coloring(&mut self, detail: usize, line: usize, long_side: usize) -> Sheet {
        let art = self.art[detail]
            .get_or_insert_with(|| Rc::new(LineArt::of(&self.preview, detail)))
            .clone();
        let (width, height) = art.size(long_side);
        Sheet {
            width,
            height,
            drawing: Drawing::Page(art, line),
        }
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
    ) -> Sheet {
        let photo = if full { &self.photo } else { &self.preview }.clone();
        let (width, height) = (photo.width, photo.height);
        let cuts = puzzle::cut(width, height, pieces, wobble, seed);
        let style = Style { depth, line, color };
        Sheet {
            width,
            height,
            drawing: Drawing::Puzzle(photo, cuts, style),
        }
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
