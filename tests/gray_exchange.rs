//! Gray exchange: generated routes O/X, input errors, and physical properties.
use ricemath_viewfactor::relations::{
    reradiating_exchange, shielded_plates_exchange, two_surface_exchange,
};
use ricemath_viewfactor::{Error, Float};
fn replay<T: Float>(text: &str) -> Result<(), Box<dyn core::error::Error>> {
    let mut xs = 0;
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        let field = |i: usize| fields.get(i).copied().ok_or("missing column");
        let mut a = [T::ZERO; 5];
        for (i, value) in a.iter_mut().enumerate() {
            *value = T::from_f64(if field(i + 1)? == "-" {
                0.0
            } else {
                field(i + 1)?.parse()?
            });
        }
        let got = match field(0)? {
            "two_surface_exchange" => two_surface_exchange(a[0], a[1], a[2], a[3], a[4]),
            "reradiating_exchange" => reradiating_exchange(a[0], a[1], a[2], a[3], a[4]),
            "shielded_plates_exchange" => {
                shielded_plates_exchange(a[0], a[1], a[2], field(4)?.parse()?)
            }
            name => return Err(format!("unknown function {name}").into()),
        };
        let error = field(10)?;
        if error != "-" {
            let actual = match got {
                Err(Error::InvalidInput { name, .. }) => format!("InvalidInput:{name}"),
                Err(Error::NoValue { .. }) => "NoValue".into(),
                other => return Err(format!("{line}: {other:?}").into()),
            };
            assert_eq!(actual, error, "{line}");
            continue;
        }
        let o: f64 = field(11)?.parse()?;
        let bound = field(14)?.parse::<f64>()? * T::EPSILON.to_f64() * field(13)?.parse::<f64>()?;
        let y = got?.to_f64();
        assert!((y - o).abs() <= bound, "{line}: got {y}, bound {bound}");
        if field(15)? != "-" {
            xs += 1;
            let x: f64 = field(15)?.parse()?;
            assert!((y - x).abs() <= bound + (x - o).abs());
        }
    }
    assert!(xs >= 45);
    Ok(())
}

#[test]
fn generated_f64() -> Result<(), Box<dyn core::error::Error>> {
    replay::<f64>(include_str!("data/gray_exchange.tsv"))
}
#[test]
fn generated_f32() -> Result<(), Box<dyn core::error::Error>> {
    replay::<f32>(include_str!("data/gray_exchange_f32.tsv"))
}
#[test]
fn black_reciprocity_shields_and_precision() -> Result<(), Error> {
    for f in [1e-6, 0.1, 0.5, 1.0] {
        assert_eq!(two_surface_exchange(1.0, 1.0, 1.0, 2.0, f)?, f);
        for exchange in [two_surface_exchange::<f64>, reradiating_exchange::<f64>] {
            let forward = exchange(0.3, 0.8, 1.0, 2.0, f)?;
            let reverse = exchange(0.8, 0.3, 2.0, 1.0, f / 2.0)?;
            assert!((forward - 2.0 * reverse).abs() < 1e-14);
        }
        let narrow = reradiating_exchange(0.3_f32, 0.8, 1.0, 2.0, f32::from_f64(f))?;
        assert!((f64::from(narrow) - reradiating_exchange(0.3, 0.8, 1.0, 2.0, f)?).abs() < 1e-6);
    }
    let mut previous = shielded_plates_exchange(0.3, 0.8, 0.2, 0)?;
    for n in 1..=100 {
        let next = shielded_plates_exchange(0.3, 0.8, 0.2, n)?;
        assert!(next < previous);
        previous = next;
    }
    assert_eq!(
        reradiating_exchange(0.3, 0.8, 1.0, 1.0, 1.0)?,
        two_surface_exchange(0.3, 0.8, 1.0, 1.0, 1.0)?
    );
    Ok(())
}

#[test]
fn invalid_inputs() {
    for bad in [0.0, -1.0, 1.01, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        for exchange in [two_surface_exchange::<f64>, reradiating_exchange::<f64>] {
            for (i, name) in ["e1", "e2", "a1", "a2", "f12"].iter().enumerate() {
                if (i == 2 || i == 3) && bad > 0.0 && bad.is_finite() {
                    continue;
                }
                let mut a = [0.5, 0.8, 0.4, 1.0, 0.2];
                a[i] = bad;
                assert!(matches!(exchange(a[0], a[1], a[2], a[3], a[4]),
                    Err(Error::InvalidInput { name: actual, .. }) if actual == *name));
            }
        }
        for (i, name) in ["e1", "e2", "e_shield"].iter().enumerate() {
            let mut a = [0.5; 3];
            a[i] = bad;
            assert!(matches!(shielded_plates_exchange(a[0], a[1], a[2], 0),
                Err(Error::InvalidInput { name: actual, .. }) if actual == *name));
        }
    }
}
