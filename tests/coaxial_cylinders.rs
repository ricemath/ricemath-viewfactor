//! Finite coaxial-cylinder reference replay and enclosure properties.
use ricemath_viewfactor::cylinder_enclosure::{
    coaxial_cylinders_inner_to_outer as inner, coaxial_cylinders_outer_to_end as end,
    coaxial_cylinders_outer_to_inner as outer, coaxial_cylinders_outer_to_self as own,
};
use ricemath_viewfactor::{Error, Float};

type View<T> = fn(T, T, T) -> Result<T, Error>;
fn views<T: Float>() -> [View<T>; 4] {
    [outer, inner, own, end]
}

#[test]
fn enclosure_reciprocity_limits_and_precision() -> Result<(), Error> {
    for (r, l) in [(1.1, 0.2), (2., 1.), (5., 10.)] {
        let a = outer(1., r, l)?;
        let b = inner(1., r, l)?;
        let c = own(1., r, l)?;
        let d = end(1., r, l)?;
        assert!((a + c + 2. * d - 1.0_f64).abs() < 1e-14);
        assert!((b - r * a).abs() < 1e-14);
        for view in views::<f64>() {
            assert!((0.0..=1.0).contains(&view(1., r, l)?));
        }
    }
    let limit = ricemath_viewfactor::tubes_2d::concentric_cylinders(1., 2.)?;
    assert!((outer(1., 2., 1e6)? - limit).abs() < 1e-6);
    for (high, low) in views::<f64>().into_iter().zip(views::<f32>()) {
        assert!((high(1., 2., 1.)? - f64::from(low(1., 2., 1.)?)).abs() < 2e-6);
        assert!((high(1e-20, 2e-20, 1e-20)? - high(1., 2., 1.)?).abs() < 1e-14);
    }
    Ok(())
}

fn replay<T: Float>(text: &str, expected_x: usize) -> Result<(), Box<dyn core::error::Error>> {
    let mut counts = [0; 4];
    let mut xs = 0;
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        let [name, a, b, l, error, o, _decimal, scale, k, x]: [&str; 10] =
            fields.try_into().map_err(|_| "bad fixture columns")?;
        let (index, view): (usize, View<T>) = match name {
            "coaxial_cylinders_outer_to_inner" => (0, outer),
            "coaxial_cylinders_inner_to_outer" => (1, inner),
            "coaxial_cylinders_outer_to_self" => (2, own),
            "coaxial_cylinders_outer_to_end" => (3, end),
            _ => return Err(format!("unknown fixture function {name}").into()),
        };
        let parse = |s: &str| s.parse::<f64>();
        let got = view(
            T::from_f64(parse(a)?),
            T::from_f64(parse(b)?),
            T::from_f64(parse(l)?),
        );
        if error != "-" {
            let actual = match got {
                Err(Error::InvalidInput { name, .. }) => format!("InvalidInput:{name}"),
                Err(Error::NoValue { .. }) => "NoValue".into(),
                _ => return Err(format!("expected {error}: {line}: {got:?}").into()),
            };
            assert_eq!(actual, error);
            continue;
        }
        *counts.get_mut(index).ok_or("bad index")? += 1;
        let y = got?.to_f64();
        let o = parse(o)?;
        let scale = parse(scale)?;
        let bound = parse(k)? * T::EPSILON.to_f64() * scale;
        assert!((y - o).abs() <= bound, "{line}: got {y}, bound {bound}");
        if x != "-" {
            xs += 1;
            let x = parse(x)?;
            assert!((x - o).abs() <= 1e-6 * scale);
            assert!((y - x).abs() <= bound + 1e-6 * scale);
        }
    }
    assert_eq!(counts, [20; 4]);
    assert_eq!(xs, expected_x);
    Ok(())
}

#[test]
fn generated_f64() -> Result<(), Box<dyn core::error::Error>> {
    replay::<f64>(include_str!("data/coaxial_cylinders.tsv"), 32)
}
#[test]
fn generated_f32() -> Result<(), Box<dyn core::error::Error>> {
    replay::<f32>(include_str!("data/coaxial_cylinders_f32.tsv"), 0)
}

#[test]
fn argument_order_before_geometry() {
    for view in views::<f64>() {
        for (a, b, l, expected) in [
            (0., 0., 0., "r_inner"),
            (1., 0., 0., "r_outer"),
            (2., 1., 0., "l"),
            (2., 1., 1., "r_outer"),
        ] {
            assert!(
                matches!(view(a, b, l), Err(Error::InvalidInput { name, .. })
                if name == expected)
            );
        }
    }
}
