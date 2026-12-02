//! Off-axis disks: generated O/X references, errors, and geometric route P.
use ricemath_viewfactor::element_views::{
    element_to_coaxial_disk as coaxial, element_to_parallel_annulus_offset as annulus,
    element_to_parallel_disk_offset as disk,
};
use ricemath_viewfactor::{Error, Float};

fn replay<T: Float>(text: &str, expected_x: usize) -> Result<(), Box<dyn core::error::Error>> {
    let mut xs = [0; 2];
    let mut counts = [0; 2];
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        assert_eq!(fields.len(), 11);
        let parse = |i: usize| -> Result<f64, core::num::ParseFloatError> { fields[i].parse() };
        let [a, b, c, d] = [parse(1)?, parse(2)?, parse(3)?, parse(4)?].map(T::from_f64);
        let (index, got) = match fields[0] {
            "element_to_parallel_disk_offset" => (0, disk(a, b, c)),
            "element_to_parallel_annulus_offset" => (1, annulus(a, b, c, d)),
            other => return Err(format!("unknown function {other}").into()),
        };
        if fields[5] != "-" {
            let error = match got {
                Err(Error::InvalidInput { name, .. }) => format!("InvalidInput:{name}"),
                Err(Error::NoValue { .. }) => "NoValue".into(),
                other => return Err(format!("{line}: {other:?}").into()),
            };
            assert_eq!(fields[5], error);
            continue;
        }
        counts[index] += 1;
        let y = got?.to_f64();
        let o = parse(6)?;
        let bound = parse(9)? * T::EPSILON.to_f64() * parse(8)?;
        assert!((y - o).abs() <= bound, "{line}: {y}, bound {bound}");
        if fields[10] != "-" {
            xs[index] += 1;
            let x = parse(10)?;
            assert!((y - x).abs() <= bound + (x - o).abs());
        }
    }
    assert_eq!(xs, [expected_x; 2]);
    assert_eq!(counts, [25; 2]);
    Ok(())
}

#[test]
fn generated_f64() -> Result<(), Box<dyn core::error::Error>> {
    replay::<f64>(include_str!("data/element_disk_offset.tsv"), 8)
}
#[test]
fn generated_f32() -> Result<(), Box<dyn core::error::Error>> {
    replay::<f32>(include_str!("data/element_disk_offset_f32.tsv"), 0)
}
#[test]
fn coaxial_additivity_decay_and_precision() -> Result<(), Error> {
    for h in [1e-6, 0.2, 1.0, 1e6] {
        assert!((disk(1.0, h, 0.0)? - coaxial(1.0, h)?).abs() < 1e-15);
        for e in [0.0, 0.5, 1.0, 2.0, 10.0] {
            let outer = disk(1.0, h, e)?;
            assert!((annulus(0.5, 1.0, h, e)? + disk(0.5, h, e)? - outer).abs() < 1e-14);
            if e >= 1.0 {
                assert!(disk(1.0, h, e + 1.0)? < outer);
            }
            let low = disk(1.0_f32, Float::from_f64(h), Float::from_f64(e))?;
            assert!((f64::from(low) - outer).abs() < 2e-6);
            let low = annulus(0.5_f32, 1.0, Float::from_f64(h), Float::from_f64(e))?;
            assert!((f64::from(low) - annulus(0.5, 1.0, h, e)?).abs() < 2e-6);
        }
    }
    for e in [0.0, 0.5, 1.0, 2.0] {
        let thin = annulus(1.0, 1.0 + 1e-12, 1.0, e)?;
        assert!(thin > 0.0);
        if e == 0.0 {
            let ro = 1.0 + 1e-12;
            let exact = (ro - 1.0) * (ro + 1.0) / (2.0 * (1.0 + ro * ro));
            assert!((thin / exact - 1.0).abs() < 1e-14);
        }
        let scaled = annulus(1e30, (1.0 + 1e-12) * 1e30, 1e30, e * 1e30)?;
        assert!((scaled / thin - 1.0).abs() < 3e-4);
    }
    Ok(())
}
#[test]
fn nonfinite_and_argument_order() {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1.0] {
        for (got, name) in [
            (disk(bad, 1.0, 0.0), "r"),
            (disk(1.0, bad, 0.0), "h"),
            (disk(1.0, 1.0, bad), "e"),
            (annulus(bad, 2.0, 1.0, 0.0), "r_inner"),
            (annulus(1.0, bad, 1.0, 0.0), "r_outer"),
            (annulus(1.0, 2.0, bad, 0.0), "h"),
            (annulus(1.0, 2.0, 1.0, bad), "e"),
        ] {
            assert!(matches!(got, Err(Error::InvalidInput { name: n, .. }) if n == name));
        }
    }
    assert!(matches!(
        disk(0.0, 0.0, -1.0),
        Err(Error::InvalidInput { name: "r", .. })
    ));
    assert!(matches!(
        annulus(2.0, 1.0, 0.0, -1.0),
        Err(Error::InvalidInput {
            name: "r_outer",
            ..
        })
    ));
}
