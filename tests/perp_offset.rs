//! Perpendicular offset rectangles: generated routes O/X and geometric route P.
use ricemath_viewfactor::offset_rectangles::{Rect, perpendicular_rectangles_offset as view};
use ricemath_viewfactor::{Error, Float, perpendicular_rectangles};

fn rect<T: Float>(x0: f64, x1: f64, y0: f64, y1: f64) -> Rect<T> {
    Rect { x0: T::from_f64(x0), x1: T::from_f64(x1), y0: T::from_f64(y0), y1: T::from_f64(y1) }
}

#[test]
fn common_edge() -> Result<(), Error> {
    for (w, h, l) in [(1.0, 1.0, 1.0), (0.1, 2.0, 3.0), (4.0, 0.2, 1.5)] {
        let got = view(rect::<f64>(0.0, w, 0.0, l), rect(0.0, h, 0.0, l))?;
        assert!((got - perpendicular_rectangles(w, h, l)?).abs() < 2e-14);
    }
    Ok(())
}
