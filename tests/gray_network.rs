//! Gray enclosure generated reference values and physical properties.
use ricemath_viewfactor::relations::{gray_enclosure_heat_flows, two_surface_exchange};
use ricemath_viewfactor::{Error, Float};

#[test]
fn two_surface_limit() -> Result<(), Error> {
    let mut q = [0.0; 2];
    gray_enclosure_heat_flows(
        2,
        &[0.0, 1.0, 1.0, 0.0],
        &[1.0; 2],
        &[0.3, 0.8],
        &[1000.0, 100.0],
        &mut [0.0; 6],
        &mut q,
    )?;
    let expected = two_surface_exchange(0.3, 0.8, 1.0, 1.0, 1.0)? * 900.0;
    assert!((q[0] - expected).abs() < 1e-12);
    Ok(())
}

fn replay<T: Float>(text: &str) -> Result<(), Box<dyn core::error::Error>> {
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let fields: Vec<_> = line.split("\t").collect();
        let field = |i: usize| fields.get(i).copied().ok_or("missing field");
        let list = |i| -> Result<Vec<T>, Box<dyn core::error::Error>> {
            field(i)?
                .split(',')
                .filter(|s| !s.is_empty())
                .map(|s| Ok(T::from_f64(s.parse()?)))
                .collect()
        };
        let (n, f, a, e, b) = (field(1)?.parse()?, list(2)?, list(3)?, list(4)?, list(5)?);
        let mut work = vec![T::ZERO; field(6)?.parse()?];
        let mut q = vec![T::ZERO; field(7)?.parse()?];
        let result = gray_enclosure_heat_flows(n, &f, &a, &e, &b, &mut work, &mut q);
        if field(8)? != "-" {
            let error = match result {
                Err(Error::InvalidInput { name, .. }) => format!("InvalidInput:{name}"),
                Err(Error::NoValue { .. }) => "NoValue".into(),
                other => return Err(format!("{line}: {other:?}").into()),
            };
            assert_eq!(error, field(8)?, "{line}");
            continue;
        }
        result?;
        let parse = |i| -> Result<Vec<f64>, Box<dyn core::error::Error>> {
            field(i)?.split(',').map(|s| Ok(s.parse()?)).collect()
        };
        let (o, x) = (parse(9)?, parse(12)?);
        let bound = field(10)?.parse::<f64>()? * field(11)?.parse::<f64>()? * T::EPSILON.to_f64();
        for ((&y, &reference), &cross) in q.iter().zip(&o).zip(&x) {
            assert!(
                (y.to_f64() - reference).abs() <= bound,
                "{line}: {y}, bound {bound}"
            );
            assert!((y.to_f64() - cross).abs() <= bound + (cross - reference).abs());
        }
        assert!(
            q.iter().map(|v| v.to_f64()).sum::<f64>().abs()
                <= o.iter().sum::<f64>().abs() + q.iter().map(|_| bound).sum::<f64>()
        );
        for (i, (&y, &area)) in q.iter().zip(&a).enumerate() {
            if e.iter().all(|&v| v == T::ONE) {
                let irradiation = f
                    .chunks_exact(n)
                    .nth(i)
                    .ok_or("row")?
                    .iter()
                    .zip(&b)
                    .fold(T::ZERO, |sum, (&factor, &power)| sum + factor * power);
                assert!(
                    (y - area * (b.get(i).copied().ok_or("power")? - irradiation))
                        .abs()
                        .to_f64()
                        <= bound
                );
            }
            if b.windows(2).all(|pair| pair.first() == pair.last()) {
                assert!(y.abs().to_f64() <= bound);
            }
        }
        if n == 2 {
            let expected = a.first().ok_or("area")?.to_f64()
                * two_surface_exchange(
                    e.first().ok_or("e")?.to_f64(),
                    e.last().ok_or("e")?.to_f64(),
                    a.first().ok_or("area")?.to_f64(),
                    a.last().ok_or("area")?.to_f64(),
                    f.get(1).ok_or("factor")?.to_f64(),
                )?
                * (b.first().ok_or("power")?.to_f64() - b.last().ok_or("power")?.to_f64());
            assert!((q.first().ok_or("q")?.to_f64() - expected).abs() <= bound);
        }
    }
    Ok(())
}
#[test]
fn generated_f64() -> Result<(), Box<dyn core::error::Error>> {
    replay::<f64>(include_str!("data/gray_network.tsv"))
}
#[test]
fn generated_f32() -> Result<(), Box<dyn core::error::Error>> {
    replay::<f32>(include_str!("data/gray_network_f32.tsv"))
}
