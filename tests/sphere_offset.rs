//! Generated solid-angle references (O/X) and geometric properties (P).
use ricemath_viewfactor::sphere_views::{
    sphere_to_coaxial_annulus as annulus, sphere_to_coaxial_disk as disk,
    sphere_to_parallel_rectangle_offset as rectangle, sphere_to_rectangle_corner as corner,
    sphere_to_triangle as triangle,
};
use ricemath_viewfactor::{Error, Float};

#[test]
fn geometric_properties() -> Result<(), Error> {
    for (a, b, h) in [(1.0, 2.0, 1.0), (0.1, 0.3, 2.0), (4.0, 0.2, 1.5)] {
        let f = rectangle(-a, a, -b, b, h)?;
        assert!((f - 4.0 * corner(a, b, h)?).abs() < 1e-14);
        let mut tiles = 0.0;
        for (x0, x1) in [(-a, 0.0), (0.0, a)] {
            for (y0, y1) in [(-b, 0.0), (0.0, b)] {
                tiles += rectangle(x0, x1, y0, y1, h)?;
            }
        }
        assert!((f - tiles).abs() < 1e-14);
        assert!((annulus(0.0, a, h)? - disk(a, h)?).abs() < 1e-14);
    }
    for (x0, x1, y0, y1, h) in [(-1., 2., -2., 3., 1.), (1., 3., 2., 4., 0.2)] {
        let (p, q, r, s) = ([x0, y0, h], [x1, y0, h], [x1, y1, h], [x0, y1, h]);
        let f = rectangle(x0, x1, y0, y1, h)?;
        assert!((f - triangle(p, q, r)? - triangle(p, r, s)?).abs() < 1e-14);
        let c = core::array::from_fn(|i| (p[i] + q[i] + r[i]) / 3.0);
        assert!(
            (triangle(p, q, r)? - triangle(p, q, c)? - triangle(q, r, c)? - triangle(r, p, c)?)
                .abs()
                < 1e-14
        );
        assert!((triangle(p, q, r)? - triangle(r, q, p)?).abs() < 1e-14);
        assert!((f - rectangle(-x1, -x0, y0, y1, h)?).abs() < 1e-14);
        for scale in [1e-30, 1e30] {
            assert!(
                (triangle(
                    p.map(|v| v * scale),
                    q.map(|v| v * scale),
                    r.map(|v| v * scale)
                )? - triangle(p, q, r)?)
                .abs()
                    < 1e-14
            );
        }
    }
    Ok(())
}

fn replay<T: Float>(text: &str) -> Result<(), Box<dyn core::error::Error>> {
    let mut counts = [0; 3];
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        let parse = |i: usize| -> Result<f64, core::num::ParseFloatError> { f[i].parse() };
        let mut a = [T::ZERO; 9];
        for (i, v) in a
            .iter_mut()
            .enumerate()
            .take_while(|(i, _)| f[i + 1] != "-")
        {
            *v = T::from_f64(parse(i + 1)?);
        }
        let (index, got) = match f[0] {
            "sphere_to_parallel_rectangle_offset" => (0, rectangle(a[0], a[1], a[2], a[3], a[4])),
            "sphere_to_coaxial_annulus" => (1, annulus(a[0], a[1], a[2])),
            "sphere_to_triangle" => (
                2,
                triangle([a[0], a[1], a[2]], [a[3], a[4], a[5]], [a[6], a[7], a[8]]),
            ),
            other => return Err(format!("unknown function {other}").into()),
        };
        counts[index] += 1;
        if f[10] != "-" {
            assert!(
                matches!(got, Err(Error::InvalidInput { name, .. }) if f[10] == format!("InvalidInput:{name}")),
                "{line}: {got:?}"
            );
            continue;
        }
        let (y, o, bound) = (
            got?.to_f64(),
            parse(11)?,
            parse(14)? * T::EPSILON.to_f64() * parse(13)?,
        );
        assert!((y - o).abs() <= bound, "{line}: {y}, bound {bound}");
        if f[15] != "-" {
            let x = parse(15)?;
            assert!((y - x).abs() <= bound + (x - o).abs());
        }
    }
    assert_eq!(counts, [8; 3]);
    Ok(())
}

#[test]
fn generated_rows() -> Result<(), Box<dyn core::error::Error>> {
    replay::<f64>(include_str!("data/sphere_offset.tsv"))?;
    replay::<f32>(include_str!("data/sphere_offset_f32.tsv"))
}

#[test]
fn nonfinite_vertices_and_check_order() {
    for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        for i in 0..9 {
            let mut p = [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]];
            p[i / 3][i % 3] = bad;
            let name = ["p0", "p1", "p2"][i / 3];
            assert!(
                matches!(triangle(p[0],p[1],p[2]), Err(Error::InvalidInput { name: n, .. }) if n == name)
            );
        }
        assert!(matches!(
            rectangle(bad, 1., 0., 1., 1.),
            Err(Error::InvalidInput { name: "x0", .. })
        ));
        assert!(matches!(
            annulus(bad, 0., bad),
            Err(Error::InvalidInput {
                name: "r_inner",
                ..
            })
        ));
    }
}
