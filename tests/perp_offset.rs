//! Perpendicular offset rectangles: generated routes O/X and geometric route P.
use ricemath_viewfactor::offset_rectangles::{Rect, perpendicular_rectangles_offset as view};
use ricemath_viewfactor::{Error, Float, perpendicular_rectangles};

fn rect<T: Float>(x0: f64, x1: f64, y0: f64, y1: f64) -> Rect<T> {
    Rect {
        x0: T::from_f64(x0),
        x1: T::from_f64(x1),
        y0: T::from_f64(y0),
        y1: T::from_f64(y1),
    }
}

#[test]
fn common_edge() -> Result<(), Error> {
    for (w, h, l) in [(1.0, 1.0, 1.0), (0.1, 2.0, 3.0), (4.0, 0.2, 1.5)] {
        let got = view(rect::<f64>(0.0, w, 0.0, l), rect(0.0, h, 0.0, l))?;
        assert!((got - perpendicular_rectangles(w, h, l)?).abs() < 2e-14);
    }
    Ok(())
}

fn replay<T: Float>(text: &str, x_count: usize) -> Result<(), Box<dyn core::error::Error>> {
    let (mut rows, mut errors, mut xs) = (0, 0, 0);
    for line in text
        .lines()
        .filter(|s| !s.starts_with('#') && !s.starts_with("function"))
    {
        let mut fields = line.split('\t');
        assert_eq!(fields.next(), Some("perpendicular_rectangles_offset"));
        let mut a = [0.0; 8];
        for v in &mut a {
            *v = fields.next().ok_or("missing argument")?.parse()?;
        }
        assert_eq!(fields.next(), Some("-"));
        let error = fields.next().ok_or("missing error")?;
        let got = view(
            rect::<T>(a[0], a[1], a[2], a[3]),
            rect(a[4], a[5], a[6], a[7]),
        );
        rows += 1;
        if error != "-" {
            errors += 1;
            match got {
                Err(Error::InvalidInput { name, .. }) => {
                    assert_eq!(error, format!("InvalidInput:{name}"));
                }
                Err(Error::NoValue { .. }) => assert_eq!(error, "NoValue"),
                other => return Err(format!("{line}: {other:?}").into()),
            }
            continue;
        }
        let o: f64 = fields.next().ok_or("missing oracle")?.parse()?;
        fields.next().ok_or("missing decimal oracle")?;
        let scale: f64 = fields.next().ok_or("missing scale")?.parse()?;
        let k: f64 = fields.next().ok_or("missing k")?.parse()?;
        let bound = k * T::EPSILON.to_f64() * scale;
        let y = got?.to_f64();
        assert!((y - o).abs() <= bound, "{line}: got {y}, bound {bound}");
        let x = fields.next().ok_or("missing X")?;
        if x != "-" {
            xs += 1;
            let x: f64 = x.parse()?;
            assert!((y - x).abs() <= bound + (x - o).abs());
        }
        assert!(fields.next().is_none());
    }
    assert_eq!(
        (rows, errors, xs),
        (52, if T::MANTISSA_DIGITS == 24 { 26 } else { 25 }, x_count)
    );
    Ok(())
}

#[test]
fn generated_f64() -> Result<(), Box<dyn core::error::Error>> {
    replay::<f64>(include_str!("data/perp_offset.tsv"), 8)
}

#[test]
fn generated_f32() -> Result<(), Box<dyn core::error::Error>> {
    replay::<f32>(include_str!("data/perp_offset_f32.tsv"), 0)
}

#[test]
fn splitting_reciprocity_and_precision() -> Result<(), Error> {
    let a = rect::<f64>(0.25, 2.0, -1.0, 2.0);
    let b = rect::<f64>(0.5, 1.5, -0.5, 1.0);
    let f = view(a, b)?;
    for (lower, upper) in [
        (Rect { x1: 1.0, ..b }, Rect { x0: 1.0, ..b }),
        (Rect { y1: 0.0, ..b }, Rect { y0: 0.0, ..b }),
    ] {
        assert!((view(a, lower)? + view(a, upper)? - f).abs() < 1e-14);
    }
    assert!((f * 5.25 - view(b, a)? * 1.5).abs() < 1e-14);
    let narrow = view(rect::<f32>(0.25, 2.0, -1.0, 2.0), rect(0.5, 1.5, -0.5, 1.0))?;
    assert!((f64::from(narrow) - f).abs() < 1e-6);
    for s in [1e-8, 1e8] {
        let scaled = view(
            rect::<f64>(0.25 * s, 2.0 * s, -s, 2.0 * s),
            rect(0.5 * s, 1.5 * s, -0.5 * s, s),
        )?;
        assert!((scaled - f).abs() < 1e-14);
    }
    Ok(())
}
