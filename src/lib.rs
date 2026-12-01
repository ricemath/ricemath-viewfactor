//! Radiation view factors (configuration factors) for `f32` and `f64`.
//!
//! The closed-form view factors of the standard configurations of the view-factor
//! catalogues: two rectangles (parallel and opposed, perpendicular with a common edge, parallel
//! in any position), coaxial disks and a disk to an annulus, the closed cylinder, a sphere to
//! a disk and to a rectangle, concentric spheres and cylinders, infinitely long strips and
//! cylinders (2D, with Hottel's crossed strings), and a differential element to a rectangle,
//! a disk and a sphere. The relations [`reciprocity`] and [`summation_remainder`] give the
//! other view factors of an enclosure. Every function returns the view factor or an
//! [`Error`], and is generic over the sealed trait [`Float`].
//!
//! The crate is unit-neutral: give all lengths of one call in one unit; a view factor
//! depends only on their ratios. Angles are in radians.
//!
//! This crate is at its start: `PLAN.md` in the repository lists the rows that build it.
//! Today the modules [`relations`] and [`rectangle_pairs`] are written. Each other module
//! holds the description of the functions that a row writes; functions are called by their
//! module path, for example `ricemath_viewfactor::rectangle_pairs::parallel_rectangles`.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing. All
//! transcendental math goes through `libm`, so results are the same bits on every platform.
//!
//! ```
//! use ricemath_viewfactor::{parallel_rectangles, reciprocity, summation_remainder};
//! // A cube: one face sees the opposite face with F = 0.19982...
//! let opposite = parallel_rectangles(1.0_f64, 1.0, 1.0).unwrap();
//! // and each of the four side faces with the rest, by symmetry and the summation rule.
//! let side = summation_remainder(&[opposite]).unwrap() / 4.0;
//! assert!((side - 0.200_043_776_075_403).abs() < 1e-14);
//! // Equal areas: reciprocity gives the same value back.
//! assert_eq!(reciprocity(side, 1.0, 1.0), Ok(side));
//! ```
#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]

mod error;
mod float;

pub mod cylinder_enclosure;
pub mod disk_pairs;
pub mod element_views;
pub mod offset_rectangles;
pub mod rectangle_pairs;
pub mod relations;
pub mod sphere_views;
pub mod strips_2d;
pub mod tubes_2d;

pub use error::Error;
pub use float::Float;

// Root-level re-exports of the functions. A function row adds nothing here: the report row of
// release 0.1 adds the re-exports of the functions that the other rows wrote.
pub use rectangle_pairs::{parallel_rectangles, perpendicular_rectangles};
pub use relations::{reciprocity, summation_remainder};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::VERSION.split('.').count(), 3);
    }
}
