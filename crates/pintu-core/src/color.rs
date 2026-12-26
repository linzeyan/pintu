use crate::{Picture, canvas};

pub type Lab = [f32; 3];

const CHROMA_WEIGHT: f32 = 1.6;

pub fn to_lab(picture: &Picture, width: usize, height: usize) -> Vec<Lab> {
    let mut lab = Vec::with_capacity(width * height);
    canvas::average(picture, width, height, |sum, count| {
        let [r, g, b] = sum.map(|v| linear(v / count / 255.0));
        let l = (0.412_221_5 * r + 0.536_332_5 * g + 0.051_446 * b).cbrt();
        let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_397 * b).cbrt();
        let s = (0.088_302_5 * r + 0.281_718_8 * g + 0.629_978_7 * b).cbrt();
        lab.push([
            0.210_454_3 * l + 0.793_617_8 * m - 0.004_072_1 * s,
            CHROMA_WEIGHT * (1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s),
            CHROMA_WEIGHT * (0.025_904 * l + 0.782_771_8 * m - 0.808_675_8 * s),
        ]);
    });
    lab
}

fn linear(v: f32) -> f32 {
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

pub fn gap(a: Lab, b: Lab) -> f32 {
    gap2(a, b).sqrt()
}

pub fn gap2(a: Lab, b: Lab) -> f32 {
    (0..3).map(|c| (a[c] - b[c]).powi(2)).sum()
}

pub fn stretch(lab: &mut [Lab]) {
    let mut light: Vec<f32> = lab.iter().map(|p| p[0]).collect();
    let last = light.len() - 1;
    let mut rank = |i: usize| *light.select_nth_unstable_by(i, f32::total_cmp).1;
    let (low, high) = (rank(last / 100), rank(last - last / 100));
    let gain = (0.95 / (high - low).max(0.01)).clamp(1.0, 1.7);
    let middle = (low + high) / 2.0;
    for p in lab {
        p[0] = 0.5 + (p[0] - middle) * gain;
    }
}
