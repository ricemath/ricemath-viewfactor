//! Polygon view factors against the mpmath fixture `tests/fixtures/polygon.tsv` and the
//! properties of the contour form (reciprocity, summation, motion, facing away, input checks).
use ricemath_viewfactor::Error;
use ricemath_viewfactor::polygon::{
    PolygonOptions, PolygonResult, polygon_view_factor, polygon_work_len,
};

type P = Vec<[f64; 3]>;
/// One fixture row: case, tolerance, polygon a, polygon b, reference `F_ab`.
type Row = (String, f64, P, P, f64);

fn parse(s: &str) -> Result<P, core::num::ParseFloatError> {
    let v = s
        .split(' ')
        .map(str::parse::<f64>)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(v.chunks(3).map(|c| [c[0], c[1], c[2]]).collect())
}

fn run(a: &[[f64; 3]], b: &[[f64; 3]]) -> Result<PolygonResult<f64>, Error> {
    let mut work = vec![[0.0; 3]; polygon_work_len(a.len(), b.len())];
    polygon_view_factor(a, b, &mut work, &PolygonOptions::default())
}

fn fixture() -> Result<Vec<Row>, Box<dyn core::error::Error>> {
    let text = std::fs::read_to_string("tests/fixtures/polygon.tsv")?;
    let mut rows = Vec::new();
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!(f.len(), 7);
        assert_eq!(f[0], "polygon_view_factor");
        rows.push((
            f[1].to_string(),
            f[2].parse()?,
            parse(f[3])?,
            parse(f[4])?,
            f[5].parse()?,
        ));
    }
    Ok(rows)
}

#[test]
fn fixture_rows_match_mpmath() -> Result<(), Box<dyn core::error::Error>> {
    let rows = fixture()?;
    assert_eq!(rows.len(), 22);
    for (case, tol, a, b, want) in rows {
        let r = run(&a, &b)?;
        assert!((r.f_ab - want).abs() <= tol, "{case}: {} vs {want}", r.f_ab);
        let area_a = r.area_a;
        assert!((r.f_ba * r.area_b - r.f_ab * area_a).abs() <= 1e-12);
        assert!(r.error_estimate >= 0.0 && r.error_estimate < 1e-8, "{case}");
    }
    Ok(())
}

#[test]
fn reciprocity_by_swapping() -> Result<(), Box<dyn core::error::Error>> {
    for (case, _, a, b, _) in fixture()? {
        if case == "disk64" || case == "skew_triangle" || case.starts_with("cut") {
            continue;
        }
        let ab = run(&a, &b)?;
        let ba = run(&b, &a)?;
        assert!((ab.f_ba - ba.f_ab).abs() <= 1e-8, "{case}");
        assert!(
            (ab.f_ab * ab.area_a - ba.f_ab * ba.area_a).abs() <= 1e-8,
            "{case}"
        );
    }
    Ok(())
}

/// The six faces of a box, each with the front to the inside.
fn box_faces(l: [f64; 3]) -> Vec<P> {
    let mut faces = Vec::new();
    for axis in 0..3 {
        for (k, side) in [0.0, 1.0].into_iter().enumerate() {
            let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
            let mut face: P = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
                .iter()
                .map(|&(s, t)| {
                    let mut p = [0.0; 3];
                    p[axis] = side * l[axis];
                    p[u] = s * l[u];
                    p[v] = t * l[v];
                    p
                })
                .collect();
            // The normal u x v points to +axis: it is the inside for side 0, so reverse side 1.
            if k == 1 {
                face.reverse();
            }
            faces.push(face);
        }
    }
    faces
}

#[test]
fn box_faces_sum_to_one() -> Result<(), Box<dyn core::error::Error>> {
    let faces = box_faces([1.0, 2.0, 3.0]);
    for a in &faces {
        let sum: f64 = faces
            .iter()
            .map(|b| run(a, b).map(|r| r.f_ab))
            .collect::<Result<Vec<_>, _>>()?
            .iter()
            .sum();
        assert!((sum - 1.0).abs() < 1e-8, "{sum}");
    }
    Ok(())
}

#[test]
fn facing_away_and_coplanar_give_zero() -> Result<(), Box<dyn core::error::Error>> {
    let a: P = vec![
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [1.0, 1.0, 0.0],
        [0.0, 1.0, 0.0],
    ];
    let same_way: P = a.iter().map(|p| [p[0], p[1], 1.0]).collect(); // both fronts up
    let r = run(&a, &same_way)?;
    assert_eq!((r.f_ab, r.f_ba), (0.0, 0.0));
    let r = run(&a, &a)?;
    assert_eq!(r.f_ab, 0.0);
    let r = run(&same_way, &a)?; // a is below the front of same_way, and its own front is up
    assert_eq!(r.f_ab, 0.0);
    Ok(())
}

#[test]
fn single_precision_agrees() -> Result<(), Box<dyn core::error::Error>> {
    let a: Vec<[f32; 3]> = vec![
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [1.0, 1.0, 0.0],
        [0.0, 1.0, 0.0],
    ];
    let b: Vec<[f32; 3]> = vec![
        [0.0, 0.0, 1.0],
        [0.0, 1.0, 1.0],
        [1.0, 1.0, 1.0],
        [1.0, 0.0, 1.0],
    ];
    let mut work = vec![[0.0_f32; 3]; 10];
    let r = polygon_view_factor(&a, &b, &mut work, &PolygonOptions::default())?;
    let want = ricemath_viewfactor::parallel_rectangles(1.0_f32, 1.0, 1.0)?;
    assert!((r.f_ab - want).abs() < 2e-4, "{} vs {want}", r.f_ab);
    Ok(())
}

fn invalid(r: Result<PolygonResult<f64>, Error>, want: &str) {
    assert!(
        matches!(r, Err(Error::InvalidInput { name, .. }) if name == want),
        "{r:?} for {want}"
    );
}

#[test]
fn invalid_inputs() {
    let a: P = vec![
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [1.0, 1.0, 0.0],
        [0.0, 1.0, 0.0],
    ];
    let b: P = vec![
        [0.0, 0.0, 1.0],
        [0.0, 1.0, 1.0],
        [1.0, 1.0, 1.0],
        [1.0, 0.0, 1.0],
    ];
    invalid(run(&a[..2], &b), "a");
    invalid(run(&a, &b[..2]), "b");
    let mut nan = a.clone();
    nan[1][0] = f64::NAN;
    invalid(run(&nan, &b), "a");
    let mut bent = b.clone();
    bent[2][2] = 1.5;
    invalid(run(&a, &bent), "b");
    let line: P = vec![[0.0, 0.0, 1.0], [1.0, 0.0, 1.0], [2.0, 0.0, 1.0]];
    invalid(run(&a, &line), "b");
    let mut work = vec![[0.0; 3]; 9];
    invalid(
        polygon_view_factor(&a, &b, &mut work, &PolygonOptions::default()),
        "work",
    );
    let mut work = vec![[0.0; 3]; 10];
    for bad in [
        PolygonOptions {
            flat_tol: 0.0,
            ..PolygonOptions::default()
        },
        PolygonOptions {
            rel_tol: f64::NAN,
            ..PolygonOptions::default()
        },
        PolygonOptions {
            max_depth: 0,
            ..PolygonOptions::default()
        },
        PolygonOptions {
            max_depth: 49,
            ..PolygonOptions::default()
        },
        PolygonOptions {
            max_leaves: 0,
            ..PolygonOptions::default()
        },
    ] {
        invalid(polygon_view_factor(&a, &b, &mut work, &bad), "options");
    }
}

#[test]
fn non_convex_polygon_that_crosses_is_refused() {
    let a: P = vec![
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [1.0, 1.0, 0.0],
        [0.0, 1.0, 0.0],
    ];
    // An L shape in the plane x = 0.5 that reaches below the plane of a.
    let l: P = vec![
        [0.5, 0.0, -1.0],
        [0.5, 1.0, -1.0],
        [0.5, 1.0, 0.0],
        [0.5, 0.5, 0.0],
        [0.5, 0.5, 1.0],
        [0.5, 0.0, 1.0],
    ];
    invalid(run(&a, &l), "b");
}
