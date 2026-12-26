use crate::puzzle::{Dice, cut, grid, knobs};
use crate::testing::{paint, pixel, whole};
use crate::{Picture, Studio};

const GRAY: [u8; 3] = [128, 128, 128];

fn gray(width: usize, height: usize) -> Picture {
    paint(width, height, |_, _| GRAY)
}

#[test]
fn pieces_are_close_to_square_and_close_to_the_count_asked_for() {
    for (width, height) in [(1600, 1067), (900, 1600), (500, 500)] {
        for pieces in [12, 24, 48, 100, 300, 500] {
            let (cols, rows) = grid(width, height, pieces);
            let stretch = (width as f32 / cols as f32) / (height as f32 / rows as f32);
            assert!((0.7..1.43).contains(&stretch), "{cols} x {rows}");
            let off = (cols * rows) as f32 / pieces as f32;
            assert!((0.8..1.25).contains(&off), "{cols} x {rows} for {pieces}");
        }
    }
}

#[test]
fn fb20261225c_knobs_have_a_neck_that_holds_the_next_piece() {
    let line = knobs(1, 0.0, &mut Dice(3));
    let width_at = |height: f32| {
        let xs: Vec<f32> = line
            .windows(2)
            .filter(|pair| (pair[0].1.abs() < height) != (pair[1].1.abs() < height))
            .map(|pair| pair[0].0)
            .collect();
        let widest = xs.iter().copied().fold(f32::MIN, f32::max);
        widest - xs.iter().copied().fold(f32::MAX, f32::min)
    };
    assert!(width_at(0.2) > width_at(0.1) * 1.15);
}

#[test]
fn a_seed_always_cuts_the_same_puzzle_and_another_seed_a_different_one() {
    let paths = |seed| cut(800, 600, 48, 0.04, seed).paths;
    assert_eq!(paths(1), paths(1));
    assert_ne!(paths(1), paths(2));
}

#[test]
fn knobs_stay_on_the_photo() {
    let cuts = cut(800, 600, 48, 0.07, 9);
    for path in &cuts.paths[1..] {
        for &(x, y) in path {
            assert!((-1.0..=801.0).contains(&x) && (-1.0..=601.0).contains(&y));
        }
    }
}

#[test]
fn the_middle_of_a_piece_keeps_the_colours_of_the_photo() {
    let studio = Studio::new(600, 400, gray(600, 400).rgba);
    let result = whole(&studio.puzzle(24, 0.0, 1.0, 1, 0x00_0000, 5, false));
    let untouched = result.rgba.chunks(4).filter(|p| p[..3] == GRAY).count();
    assert!(untouched * 2 > 600 * 400, "{untouched}");
}

#[test]
fn fb20261225d_light_falls_from_the_top_left_on_every_piece() {
    let studio = Studio::new(600, 600, gray(600, 600).rgba);
    let result = whole(&studio.puzzle(1, 0.0, 1.0, 0, 0x00_0000, 5, false));
    assert!(pixel(&result, 300, 5)[0] > 128 && pixel(&result, 5, 300)[0] > 128);
    assert!(pixel(&result, 300, 594)[0] < 128 && pixel(&result, 594, 300)[0] < 128);
}

#[test]
fn cut_lines_take_the_chosen_colour() {
    let studio = Studio::new(600, 600, gray(600, 600).rgba);
    let result = whole(&studio.puzzle(1, 0.0, 0.0, 2, 0xff_8800, 5, false));
    assert_eq!(pixel(&result, 0, 300), [0xff, 0x88, 0x00]);
}

#[test]
fn the_download_has_every_pixel_and_the_same_cuts_as_the_preview() {
    let studio = Studio::new(3200, 2400, gray(3200, 2400).rgba);
    let preview = whole(&studio.puzzle(24, 0.04, 0.0, 2, 0x00_0000, 5, false));
    let full = whole(&studio.puzzle(24, 0.04, 0.0, 2, 0x00_0000, 5, true));
    assert_eq!((preview.width, full.width), (1600, 3200));
    let differing = (0..preview.width * preview.height)
        .filter(|i| {
            let (x, y) = (i % preview.width, i / preview.width);
            let gap = pixel(&preview, x, y)[0].abs_diff(pixel(&full, x * 2, y * 2)[0]);
            gap > 100
        })
        .count();
    assert!(
        differing < preview.width * preview.height / 200,
        "{differing}"
    );
}

#[test]
fn a_picture_drawn_in_strips_has_no_seams() {
    let mut studio = Studio::new(
        600,
        400,
        paint(600, 400, |x, y| [x as u8, y as u8, 90]).rgba,
    );
    let puzzle = studio.puzzle(48, 0.07, 0.9, 2, 0xff_8800, 5, true);
    for sheet in [puzzle, studio.coloring(1, 2, 900)] {
        let strips = (0..sheet.height).step_by(7);
        let joined: Vec<u8> = strips.flat_map(|top| sheet.rgba(top, 7)).collect();
        assert!(joined == whole(&sheet).rgba);
    }
}
