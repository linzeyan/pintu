use crate::puzzle::Dice;
use crate::testing::{dark_runs, paint, pixel, white_areas, whole};
use crate::{Picture, Studio, coloring::LineArt};

const SKY: [u8; 3] = [150, 200, 240];
const SUN: [u8; 3] = [250, 210, 60];
const HILL: [u8; 3] = [90, 160, 70];
const FRAME_RUNS: usize = 2;

fn landscape(width: usize, height: usize) -> Picture {
    let (w, h) = (width as f32, height as f32);
    paint(width, height, move |x, y| {
        if (x / w - 0.3).hypot((y - h * 0.3) / w) < 0.12 {
            SUN
        } else if y > h * 0.7 {
            HILL
        } else {
            SKY
        }
    })
}

fn noisy(mut base: impl FnMut(f32, f32) -> [u8; 3], amount: f32) -> Picture {
    let mut dice = Dice(1);
    paint(600, 400, move |x, y| {
        let noise = dice.spread(amount);
        base(x, y).map(|v| (f32::from(v) + noise).clamp(0.0, 255.0) as u8)
    })
}

#[test]
fn fb20261225a_every_shape_becomes_its_own_closed_area() {
    let page = whole(&Studio::new(600, 400, landscape(600, 400).rgba).coloring(1, 0, 1600));
    assert_eq!(white_areas(&page), 3);
}

#[test]
fn grass_and_fur_do_not_fill_the_page_with_specks() {
    let page = LineArt::of(&noisy(|_, _| HILL, 45.0), 0);
    assert_eq!(page.count(), 1);
}

#[test]
fn texture_does_not_hide_the_shape_it_covers() {
    let half = |x: f32, _: f32| if x < 300.0 { HILL } else { SUN };
    assert_eq!(LineArt::of(&noisy(half, 45.0), 0).count(), 2);
}

#[test]
fn a_soft_gradient_is_not_cut_into_bands() {
    let sky = paint(600, 400, |x, _| [100, 140, (120.0 + x / 6.0) as u8]);
    assert_eq!(LineArt::of(&sky, 1).count(), 1);
}

#[test]
fn a_black_outline_stays_one_line() {
    let ring = paint(600, 600, |x, y| match (x - 300.0).hypot(y - 300.0) {
        r if r > 200.0 => SKY,
        r if r > 190.0 => [17, 17, 17],
        _ => SUN,
    });
    let page = whole(&Studio::new(600, 600, ring.rgba).coloring(1, 0, 1600));
    assert_eq!(dark_runs(&page, 800) - FRAME_RUNS, 2);
}

#[test]
fn fb20261225b_the_same_picture_gives_the_same_page_at_any_resolution() {
    let sizes = [(300, 200), (900, 600), (2700, 1800)];
    let counts = sizes.map(|(w, h)| LineArt::of(&landscape(w, h), 1).count());
    assert_eq!(counts, [3, 3, 3]);
}

#[test]
fn more_detail_never_means_fewer_areas() {
    let scene = noisy(
        |x, y| {
            let ripple = ((x / 23.0).sin() + (y / 17.0).cos()) * 40.0;
            [120, (120.0 + ripple) as u8, 90]
        },
        10.0,
    );
    let counts = [0, 1, 2].map(|detail| LineArt::of(&scene, detail).count());
    assert!(counts.is_sorted(), "{counts:?}");
}

#[test]
fn line_thickness_keeps_its_share_of_the_page() {
    let mut studio = Studio::new(600, 400, landscape(600, 400).rgba);
    let mut hill_line = |line, long_side| {
        let page = whole(&studio.coloring(1, line, long_side));
        let x = page.width / 2;
        let middle = page.height / 2..page.height * 9 / 10;
        middle.filter(|&y| pixel(&page, x, y)[0] < 128).count() as f32 / long_side as f32
    };
    let (preview, print) = (hill_line(1, 1600), hill_line(1, 3508));
    assert!((preview - print).abs() < 0.0007, "{preview} {print}");
    assert!(hill_line(2, 1600) > hill_line(0, 1600) * 2.0);
}

#[test]
fn odd_sizes_still_give_a_page() {
    for (width, height) in [(1, 1), (1, 400), (700, 2), (5, 5)] {
        let photo = landscape(width, height);
        let page = Studio::new(width, height, photo.rgba).coloring(0, 1, 800);
        assert_eq!(page.width.max(page.height), 800);
    }
}
