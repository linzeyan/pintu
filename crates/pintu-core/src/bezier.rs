#[derive(Clone, Copy, Debug)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

impl Point {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

/// Generate the polyline for one puzzle edge from P0 to P1.
/// `tab_dir`: +1 = tab protrudes to the right/down, -1 = blank (inward).
pub fn generate_edge_path(p0: Point, p1: Point, tab_dir: f32, tab_size: f32) -> Vec<Point> {
    let dx = p1.x - p0.x;
    let dy = p1.y - p0.y;
    let len = (dx * dx + dy * dy).sqrt();

    let ux = dx / len;
    let uy = dy / len;
    let px = -uy;
    let py = ux;

    let h = len * tab_size * tab_dir;

    let pt = |t: f32, n: f32| -> Point {
        Point::new(p0.x + ux * len * t + px * n, p0.y + uy * len * t + py * n)
    };

    let a = pt(0.35, 0.0);
    let b = pt(0.35, h * 0.3);
    let e = pt(0.40, h);
    let f = pt(0.60, h);
    let c = pt(0.65, h * 0.3);
    let d = pt(0.65, 0.0);

    let mut path = Vec::with_capacity(64);
    path.push(p0);
    path.push(a);

    let ctrl1 = b;
    let ctrl2 = pt(0.375, h);
    flatten_cubic(&mut path, a, ctrl1, ctrl2, e);

    let ctrl1 = pt(0.40, h * 1.2);
    let ctrl2 = pt(0.60, h * 1.2);
    flatten_cubic(&mut path, e, ctrl1, ctrl2, f);

    let ctrl1 = pt(0.625, h);
    let ctrl2 = c;
    flatten_cubic(&mut path, f, ctrl1, ctrl2, d);

    path.push(p1);

    path
}

/// Recursively flatten a cubic Bezier curve into line segments (tolerance 0.5px).
pub(crate) fn flatten_cubic(out: &mut Vec<Point>, p0: Point, p1: Point, p2: Point, p3: Point) {
    let mx = 0.5 * (p0.x + p3.x);
    let my = 0.5 * (p0.y + p3.y);
    let cx = 0.25 * p0.x + 0.5 * p1.x + 0.25 * p2.x;
    let cy = 0.25 * p0.y + 0.5 * p1.y + 0.25 * p2.y;
    let err = ((mx - cx) * (mx - cx) + (my - cy) * (my - cy)).sqrt();

    if err < 0.5 {
        out.push(p3);
        return;
    }

    let m01 = mid(p0, p1);
    let m12 = mid(p1, p2);
    let m23 = mid(p2, p3);
    let m012 = mid(m01, m12);
    let m123 = mid(m12, m23);
    let m0123 = mid(m012, m123);

    flatten_cubic(out, p0, m01, m012, m0123);
    flatten_cubic(out, m0123, m123, m23, p3);
}

pub(crate) fn mid(a: Point, b: Point) -> Point {
    Point::new((a.x + b.x) * 0.5, (a.y + b.y) * 0.5)
}

#[cfg(test)]
#[path = "bezier_tests.rs"]
mod tests;
