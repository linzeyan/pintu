use super::*;

fn pt(x: f32, y: f32) -> Point {
    Point::new(x, y)
}

#[test]
fn test_edge_path_starts_at_p0() {
    let path = generate_edge_path(pt(0.0, 0.0), pt(100.0, 0.0), 1.0, 0.3);
    assert!((path[0].x - 0.0).abs() < 0.01);
    assert!((path[0].y - 0.0).abs() < 0.01);
}

#[test]
fn test_edge_path_ends_at_p1() {
    let path = generate_edge_path(pt(0.0, 0.0), pt(100.0, 0.0), 1.0, 0.3);
    let last = *path.last().unwrap();
    assert!((last.x - 100.0).abs() < 0.01);
    assert!((last.y - 0.0).abs() < 0.01);
}

#[test]
fn test_edge_path_negative_tab_dir() {
    // Blank (inward) should also have correct endpoints.
    let path = generate_edge_path(pt(0.0, 0.0), pt(100.0, 0.0), -1.0, 0.3);
    assert!((path[0].x - 0.0).abs() < 0.01);
    let last = *path.last().unwrap();
    assert!((last.x - 100.0).abs() < 0.01);
}

#[test]
fn test_edge_path_vertical_edge() {
    // Vertical edge (x=const, y varies)
    let path = generate_edge_path(pt(50.0, 0.0), pt(50.0, 80.0), 1.0, 0.3);
    assert!((path[0].y - 0.0).abs() < 0.01);
    let last = *path.last().unwrap();
    assert!((last.y - 80.0).abs() < 0.01);
}

#[test]
fn test_edge_path_has_multiple_points() {
    let path = generate_edge_path(pt(0.0, 0.0), pt(100.0, 0.0), 1.0, 0.3);
    assert!(
        path.len() > 4,
        "Bezier should subdivide into multiple points"
    );
}

#[test]
fn test_flatten_cubic_flat_curve_base_case() {
    // A straight line as a cubic Bezier → already flat, should only push p3.
    let p0 = pt(0.0, 0.0);
    let p1 = pt(1.0, 0.0); // control points on the line
    let p2 = pt(2.0, 0.0);
    let p3 = pt(3.0, 0.0);
    let mut out = vec![p0];
    flatten_cubic(&mut out, p0, p1, p2, p3);
    let last = *out.last().unwrap();
    assert!((last.x - 3.0).abs() < 0.01);
}

#[test]
fn test_flatten_cubic_curved_subdivides() {
    // A curve with high curvature should produce many points.
    let p0 = pt(0.0, 0.0);
    let p1 = pt(0.0, 100.0); // extreme control points
    let p2 = pt(100.0, 100.0);
    let p3 = pt(100.0, 0.0);
    let mut out = vec![p0];
    flatten_cubic(&mut out, p0, p1, p2, p3);
    assert!(out.len() > 2, "curved Bezier should subdivide");
}

#[test]
fn test_mid_point() {
    let a = pt(0.0, 0.0);
    let b = pt(10.0, 4.0);
    let m = mid(a, b);
    assert!((m.x - 5.0).abs() < 0.001);
    assert!((m.y - 2.0).abs() < 0.001);
}

#[test]
fn test_edge_path_tab_size_affects_shape() {
    let small = generate_edge_path(pt(0.0, 0.0), pt(100.0, 0.0), 1.0, 0.15);
    let large = generate_edge_path(pt(0.0, 0.0), pt(100.0, 0.0), 1.0, 0.45);
    // Larger tab_size → more deviation → different points
    let small_max_y = small.iter().map(|p| p.y.abs()).fold(0.0f32, f32::max);
    let large_max_y = large.iter().map(|p| p.y.abs()).fold(0.0f32, f32::max);
    assert!(
        large_max_y > small_max_y,
        "larger tab_size should protrude more"
    );
}
