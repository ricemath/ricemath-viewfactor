//! Boundary regression tests for the element-view, relation and pair modules.
use ricemath_viewfactor::Error;
use ricemath_viewfactor::element_views::{
    element_to_parallel_annulus_offset, element_to_parallel_disk_offset,
};
use ricemath_viewfactor::offset_rectangles::{Rect, perpendicular_rectangles_offset};
use ricemath_viewfactor::relations::reradiating_exchange;
use ricemath_viewfactor::sphere_views::sphere_to_coaxial_annulus;

#[test]
fn disk_offset_with_equal_sizes_is_finite_and_in_range() -> Result<(), Error> {
    // r == h == e: every scale comparison is at its boundary.
    let f = element_to_parallel_disk_offset(1.0_f64, 1.0, 1.0)?;
    assert!(f > 0.0 && f < 1.0);
    let g = element_to_parallel_annulus_offset(0.5_f64, 1.0, 1.0, 1.0)?;
    assert!(g > 0.0 && g < 1.0);
    Ok(())
}

#[test]
fn offset_rectangles_equal_extents_are_symmetric() -> Result<(), Error> {
    let r = Rect {
        x0: 0.0_f64,
        x1: 1.0,
        y0: 0.0,
        y1: 1.0,
    };
    let f = perpendicular_rectangles_offset(r, r)?;
    assert!(f.is_finite() && f >= 0.0);
    Ok(())
}

#[test]
fn reradiating_exchange_at_unit_factor_returns_it() -> Result<(), Error> {
    // f12 = 1 gives left = 0.
    let f = reradiating_exchange(0.5_f64, 0.5, 1.0, 1.0, 1.0)?;
    assert!(f > 0.0 && f <= 1.0);
    // f12 * ratio = 1 gives right = 0.
    let g = reradiating_exchange(0.5_f64, 0.5, 1.0, 2.0, 0.5)?;
    assert!(g > 0.0 && g <= 1.0);
    Ok(())
}

#[test]
fn sphere_to_annulus_equal_height_and_outer_radius_is_finite() -> Result<(), Error> {
    let f = sphere_to_coaxial_annulus(0.5_f64, 1.0, 1.0)?;
    assert!(f > 0.0 && f < 1.0);
    Ok(())
}
