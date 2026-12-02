//! Gray enclosure generated reference values and physical properties.
use ricemath_viewfactor::relations::{gray_enclosure_heat_flows, two_surface_exchange};
use ricemath_viewfactor::{Error, Float};

#[test]
fn two_surface_limit() -> Result<(), Error> {
    let mut q = [0.0; 2];
    gray_enclosure_heat_flows(2, &[0.0, 1.0, 1.0, 0.0], &[1.0; 2], &[0.3, 0.8],
        &[1000.0, 100.0], &mut [0.0; 6], &mut q)?;
    let expected = two_surface_exchange(0.3, 0.8, 1.0, 1.0, 1.0)? * 900.0;
    assert!((q[0] - expected).abs() < 1e-12);
    Ok(())
}
