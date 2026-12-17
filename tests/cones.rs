//! Cone and frustum values against the mpmath fixture `tests/fixtures/cones.tsv`.
use ricemath_viewfactor::Error;
use ricemath_viewfactor::cones::{
    cone_lateral_to_base, cone_lateral_to_lateral, frustum_end_to_lateral, frustum_lateral_to_end,
    frustum_lateral_to_lateral,
};

#[test]
fn fixture_rows_match_mpmath() -> Result<(), Box<dyn core::error::Error>> {
    let text = std::fs::read_to_string("tests/fixtures/cones.tsv")?;
    let mut n = 0;
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!(f.len(), 6);
        let num = |i: usize| f[i].parse::<f64>();
        let want = num(4)?;
        let got = match f[0] {
            "cone_lateral_to_base" => cone_lateral_to_base(num(1)?)?,
            "cone_lateral_to_lateral" => cone_lateral_to_lateral(num(1)?)?,
            "frustum_end_to_lateral" => frustum_end_to_lateral(num(1)?, num(2)?, num(3)?)?,
            "frustum_lateral_to_end" => frustum_lateral_to_end(num(1)?, num(2)?, num(3)?)?,
            "frustum_lateral_to_lateral" => frustum_lateral_to_lateral(num(1)?, num(2)?, num(3)?)?,
            other => return Err(format!("unknown function {other}").into()),
        };
        assert!((got - want).abs() <= 1e-12, "{line}: {got} vs {want}");
        n += 1;
    }
    assert_eq!(n, 25);
    Ok(())
}

#[test]
fn frustum_tends_to_cone() -> Result<(), Error> {
    // Small r_other and h = r_end / tan(alpha): the frustum is the cone.
    let alpha: f64 = 0.5;
    let h = 1.0 / alpha.tan();
    let f = frustum_lateral_to_end(1.0, 1e-9, h)?;
    assert!((f - cone_lateral_to_base(alpha)?).abs() < 1e-6);
    Ok(())
}

#[test]
fn invalid_inputs() {
    for bad in [0.0, -1.0, f64::NAN, core::f64::consts::FRAC_PI_2, 2.0] {
        assert!(matches!(
            cone_lateral_to_base(bad),
            Err(Error::InvalidInput { name, .. }) if name == "half_angle"
        ));
    }
    assert!(matches!(
        frustum_end_to_lateral(1.0, f64::NAN, 1.0),
        Err(Error::InvalidInput { name, .. }) if name == "r_other"
    ));
    assert!(matches!(
        frustum_lateral_to_lateral(1.0, 1.0, 0.0),
        Err(Error::InvalidInput { name, .. }) if name == "h"
    ));
}
