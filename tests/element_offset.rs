//! Offset element views: generated routes O/X, errors and geometric route P.
use ricemath_viewfactor::element_views::{
    element_to_parallel_rectangle as parallel_corner,
    element_to_parallel_rectangle_offset as parallel,
    element_to_perpendicular_rectangle as perpendicular_corner,
    element_to_perpendicular_rectangle_offset as perpendicular,
};
use ricemath_viewfactor::{Error, Float};

fn replay<T: Float>(text: &str, expected_x: usize) -> Result<(), Box<dyn core::error::Error>> {
    let mut xs = [0; 2];
    let mut rows = [0; 2];
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        assert_eq!(fields.len(), 16);
        let parse = |i: usize| -> Result<f64, core::num::ParseFloatError> { fields[i].parse() };
        let mut a = [T::ZERO; 5];
        for (i, v) in a.iter_mut().enumerate() {
            *v = T::from_f64(parse(i + 1)?);
        }
        let [a, b, c, d, e] = a;
        let (index, got) = match fields[0] {
            "element_to_parallel_rectangle_offset" => (0, parallel(a, b, c, d, e)),
            "element_to_perpendicular_rectangle_offset" => (1, perpendicular(a, b, c, d, e)),
            other => return Err(format!("unknown function {other}").into()),
        };
        rows[index] += 1;
        if fields[10] != "-" {
            let error = match got {
                Err(Error::InvalidInput { name, .. }) => format!("InvalidInput:{name}"),
                Err(Error::NoValue { .. }) => "NoValue".into(),
                other => return Err(format!("{line}: {other:?}").into()),
            };
            assert_eq!(fields[10], error);
            continue;
        }
        let y = got?.to_f64();
        let o = parse(11)?;
        let bound = parse(14)? * T::EPSILON.to_f64() * parse(13)?;
        assert!((y - o).abs() <= bound, "{line}: {y}, bound {bound}");
        if fields[15] != "-" {
            xs[index] += 1;
            let x = parse(15)?;
            assert!((y - x).abs() <= bound + (x - o).abs());
        }
    }
    assert!(rows.iter().all(|&n| n >= 20));
    assert_eq!(xs, [expected_x; 2]);
    Ok(())
}

#[test]
fn generated_f64() -> Result<(), Box<dyn core::error::Error>> {
    nonfinite::<f64>();
    replay::<f64>(include_str!("data/element_offset.tsv"), 8)
}

#[test]
fn generated_f32() -> Result<(), Box<dyn core::error::Error>> {
    nonfinite::<f32>();
    replay::<f32>(include_str!("data/element_offset_f32.tsv"), 0)
}

#[test]
fn corners_tiles_symmetry_and_precision() -> Result<(), Error> {
    for (a, b, c) in [(1.0, 1.0, 1.0), (0.1, 2.0, 3.0), (4.0, 0.2, 1.5)] {
        assert!((parallel(0.0, a, 0.0, b, c)? - parallel_corner(a, b, c)?).abs() < 1e-14);
        assert!((perpendicular(c, 0.0, a, 0.0, b)? - perpendicular_corner(a, b, c)?).abs() < 1e-14);
        let mut tiled = 0.0;
        for (x0, x1) in [(-a, 0.0), (0.0, a)] {
            for (y0, y1) in [(-b, 0.0), (0.0, b)] {
                tiled += parallel(x0, x1, y0, y1, c)?;
            }
        }
        assert!((tiled - parallel(-a, a, -b, b, c)?).abs() < 1e-14);
    }
    let p = parallel(-0.5, 2.0, 0.2, 3.0, 1.0)?;
    assert!((p - parallel(-2.0, 0.5, 0.2, 3.0, 1.0)?).abs() < 1e-14);
    assert!((p - parallel(-0.5, 2.0, -3.0, -0.2, 1.0)?).abs() < 1e-14);
    let q = perpendicular(1.0, -0.5, 2.0, 0.2, 3.0)?;
    assert!((q - perpendicular(1.0, -2.0, 0.5, 0.2, 3.0)?).abs() < 1e-14);
    assert!(
        (q - perpendicular(1.0, -0.5, 2.0, 0.2, 1.0)? - perpendicular(1.0, -0.5, 2.0, 1.0, 3.0)?)
            .abs()
            < 1e-14
    );
    assert!((p - f64::from(parallel(-0.5_f32, 2.0, 0.2, 3.0, 1.0)?)).abs() < 1e-6);
    assert!((q - f64::from(perpendicular(1.0_f32, -0.5, 2.0, 0.2, 3.0)?)).abs() < 1e-6);
    Ok(())
}

fn nonfinite<T: Float>() {
    for (view, base, names) in [
        (
            parallel::<T> as fn(T, T, T, T, T) -> Result<T, Error>,
            [0., 1., 0., 1., 1.],
            ["x0", "x1", "y0", "y1", "c"],
        ),
        (
            perpendicular::<T>,
            [1., 0., 1., 0., 1.],
            ["d", "y0", "y1", "z0", "z1"],
        ),
    ] {
        for (i, name) in names.into_iter().enumerate() {
            for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                let mut a = base.map(T::from_f64);
                a[i] = T::from_f64(bad);
                let [a, b, c, d, e] = a;
                assert!(
                    matches!(view(a,b,c,d,e), Err(Error::InvalidInput { name: n, .. }) if n == name)
                );
            }
        }
    }
}
