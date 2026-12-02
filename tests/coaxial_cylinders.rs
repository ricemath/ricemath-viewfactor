//! Finite coaxial-cylinder reference replay and enclosure properties.
use ricemath_viewfactor::cylinder_enclosure::{
    coaxial_cylinders_inner_to_outer as inner,
    coaxial_cylinders_outer_to_end as end,
    coaxial_cylinders_outer_to_inner as outer,
    coaxial_cylinders_outer_to_self as own,
};
use ricemath_viewfactor::{Error, Float};

type View<T> = fn(T, T, T) -> Result<T, Error>;
fn views<T: Float>() -> [View<T>; 4] { [outer, inner, own, end] }

#[test]
fn enclosure_reciprocity_limits_and_precision() -> Result<(), Error> {
    for (r, l) in [(1.1, 0.2), (2., 1.), (5., 10.)] {
        let a = outer(1., r, l)?;
        let b = inner(1., r, l)?;
        let c = own(1., r, l)?;
        let d = end(1., r, l)?;
        assert!((a + c + 2. * d - 1.0_f64).abs() < 1e-14);
        assert!((b - r * a).abs() < 1e-14);
        for view in views::<f64>() { assert!((0.0..=1.0).contains(&view(1., r, l)?)); }
    }
    let limit = ricemath_viewfactor::tubes_2d::concentric_cylinders(1., 2.)?;
    assert!((outer(1., 2., 1e6)? - limit).abs() < 1e-6);
    for (high, low) in views::<f64>().into_iter().zip(views::<f32>()) {
        assert!((high(1., 2., 1.)? - f64::from(low(1., 2., 1.)?)).abs() < 2e-6);
        assert!((high(1e-20, 2e-20, 1e-20)? - high(1., 2., 1.)?).abs() < 1e-14);
    }
    Ok(())
}
