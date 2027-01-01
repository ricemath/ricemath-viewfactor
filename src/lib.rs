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
//! # Floating-point arithmetic policy
//!
//! General algorithms and types use the caller's type: `f32` arithmetic for `f32`
//! inputs and `f64` arithmetic for `f64` inputs. A formula with published `f64`
//! coefficients uses `f64` intermediates and rounds once to the result type.
//! This does not promote all closed-form geometry calculations to `f64`.
//! The finite coaxial-cylinder functions have a spec-specific exception: `f32`
//! inputs use `f64` geometry intermediates, rounded to `f32` before reciprocity
//! and the enclosure sum (`spec/coaxial_cylinders.yaml`). [`Float`] describes
//! the primitive operations; each function's input domain and units still apply.
//!
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! All modules are written. Every function and [`Rect`] are available at the crate root
//! and through their module paths, for example
//! `ricemath_viewfactor::rectangle_pairs::parallel_rectangles`.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing. All
//! transcendental math goes through `libm`, so results are the same bits on every platform.
//! The crate has two dependencies: `libm`, for the elementary functions, and `ricemath-core`,
//! the shared number crate that supplies the measured-value types and warnings used by the
//! uncertainty module.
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
#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]
#![cfg_attr(feature = "simd", deny(unsafe_code))]

mod error;
mod float;
mod number;

#[cfg(feature = "simd")]
#[cfg_attr(
    any(target_arch = "x86_64", target_arch = "aarch64"),
    expect(
        unsafe_code,
        reason = "the SIMD kernels call std::arch intrinsics, which need unsafe; safe Rust in core cannot express them"
    )
)]
mod simd;

pub mod batch;
pub mod cones;
pub mod cylinder_enclosure;
pub mod disk_pairs;
pub mod element_views;
pub mod offset_rectangles;
pub mod polygon;
pub mod rectangle_pairs;
pub mod relations;
pub mod sphere_views;
pub mod strips_2d;
pub mod tubes_2d;
pub mod uncertain;

pub use batch::BatchError;
pub use batch::batch_kernel;
pub use batch::concentric_spheres_batch;
pub use batch::reciprocity_batch;
pub use batch::two_surface_exchange_batch;
pub use error::Error;
pub use float::Float;
pub use number::{ExactNumber, Fraction};

// Root-level re-exports of all implemented functions and the rectangle input type.
pub use cylinder_enclosure::{
    cylinder_end_to_end, cylinder_end_to_side, cylinder_side_to_end, cylinder_side_to_self,
};
pub use disk_pairs::{coaxial_disks, disk_to_coaxial_annulus};
pub use element_views::{
    element_to_coaxial_disk, element_to_parallel_rectangle, element_to_perpendicular_rectangle,
    element_to_sphere,
};
pub use offset_rectangles::{Rect, parallel_rectangles_offset};
pub use rectangle_pairs::{parallel_rectangles, perpendicular_rectangles};
pub use relations::{reciprocity, summation_remainder};
pub use sphere_views::{concentric_spheres, sphere_to_coaxial_disk, sphere_to_rectangle_corner};
pub use strips_2d::{crossed_strings, parallel_strips, parallel_strips_offset, strips_common_edge};
pub use tubes_2d::{
    concentric_cylinders, parallel_cylinders, plane_to_tube_row, strip_to_cylinder,
};

/// The crate version, from `Cargo.toml`.
///
/// Units: unitless package metadata. Domain: the package's semantic-version string;
/// reading it cannot fail. API-contract basis: Cargo's `CARGO_PKG_VERSION` value,
/// not a radiation formula.
///
/// ```
/// use ricemath_viewfactor::VERSION;
///
/// // The version has three numeric components, such as major.minor.patch.
/// let components: Vec<_> = VERSION.split('.').collect();
/// assert_eq!(components.len(), 3);
/// assert!(components.iter().all(|part| part.parse::<u64>().is_ok()));
/// ```
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::VERSION.split('.').count(), 3);
    }
}
