//! Generated annulus references and geometric superposition properties.
use ricemath_viewfactor::disk_pairs::{
    annulus_to_coaxial_annulus as rings, annulus_to_coaxial_disk as disk,
    coaxial_disks, disk_to_coaxial_annulus,
};
use ricemath_viewfactor::{Error, Float};

#[test]
fn reciprocity_splitting_and_disk_limits() -> Result<(), Error> {
    for h in [0.01, 0.5, 2.0, 100.0] {
        for (a, b, c, d) in [(0.0, 1.0, 0.0, 2.0), (0.2, 1.0, 0.4, 1.5)] {
            let f = rings(a, b, c, d, h)?;
            let area1 = (b - a) * (b + a);
            let area2 = (d - c) * (d + c);
            assert!((area1 * f - area2 * rings(c, d, a, b, h)?).abs() < 1e-13);
            let m = (c + d) / 2.0;
            assert!((f - rings(a, b, c, m, h)? - rings(a, b, m, d, h)?).abs() < 1e-13);
            let m = (a + b) / 2.0;
            let split = (m - a) * (m + a) * rings(a, m, c, d, h)?
                + (b - m) * (b + m) * rings(m, b, c, d, h)?;
            assert!((area1 * f - split).abs() < 1e-13);
            assert!((0.0..=1.0).contains(&f));
        }
        assert!((disk(0.0, 1.0, 2.0, h)? - coaxial_disks(1.0, 2.0, h)?).abs() < 1e-15);
        assert!((rings(0.0, 1.0, 0.5, 2.0, h)?
            - disk_to_coaxial_annulus(1.0, 0.5, 2.0, h)?).abs() < 1e-15);
        assert!((rings(0.5, 1.0, 0.0, 2.0, h)? - disk(0.5, 1.0, 2.0, h)?).abs() < 1e-15);
    }
    Ok(())
}

#[test]
fn invalid_inputs_in_argument_order() {
    for bad in [-1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        for (got, expected) in [
            (disk(bad, 2.0, 1.0, 1.0), "r_inner"),
            (disk(1.0, bad, 1.0, 1.0), "r_outer"),
            (disk(1.0, 2.0, bad, 1.0), "r2"),
            (disk(1.0, 2.0, 1.0, bad), "h"),
            (rings(bad, 2.0, 1.0, 2.0, 1.0), "r1_inner"),
            (rings(1.0, bad, 1.0, 2.0, 1.0), "r1_outer"),
            (rings(1.0, 2.0, bad, 2.0, 1.0), "r2_inner"),
            (rings(1.0, 2.0, 1.0, bad, 1.0), "r2_outer"),
            (rings(1.0, 2.0, 1.0, 2.0, bad), "h"),
            (rings(1.0, 1.0, bad, 0.0, 0.0), "r1_outer"),
        ] {
            assert!(matches!(got, Err(Error::InvalidInput { name, .. }) if name == expected));
        }
    }
    for (got, expected) in [
        (disk(1.0, 1.0, 0.0, 0.0), "r_outer"),
        (disk(0.0, 1.0, 0.0, 0.0), "r2"),
        (disk(0.0, 1.0, 1.0, 0.0), "h"),
        (rings(0.0, 1.0, 1.0, 1.0, 0.0), "r2_outer"),
    ] {
        assert!(matches!(got, Err(Error::InvalidInput { name, .. }) if name == expected));
    }
}
