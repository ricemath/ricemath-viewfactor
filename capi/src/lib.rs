//! Stateless C interface. Outputs are written only on code 0; returned strings are static.
#![cfg_attr(not(feature = "std"), no_std)]
use core::ffi::c_char;
use ricemath_viewfactor::{Error, Rect};
/// Correlated propagation exports (optional uncertainty header).
pub mod measured;
/// Integer and ratio input forms.
pub mod number_forms;
pub use number_forms::*;
pub mod propagate;
// The core functions return errors and do not panic. A static library is the last Rust
// artifact of a firmware image, so it must hold the handler; firmware links one Rust static library only.
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}
/// Success: the output was written.
pub const RM_VIEWFACTOR_OK: i32 = 0;
/// An argument is invalid (`Error::InvalidInput`).
pub const RM_VIEWFACTOR_INVALID_INPUT: i32 = 1;
/// Valid arguments give no value (`Error::NoValue`).
pub const RM_VIEWFACTOR_NO_VALUE: i32 = 2;
/// A required pointer is null.
pub const RM_VIEWFACTOR_NULL_POINTER: i32 = 3;
/// The computation panicked.
pub const RM_VIEWFACTOR_PANIC: i32 = 4;
/// An error variant unknown to this interface.
pub const RM_VIEWFACTOR_UNKNOWN_ERROR: i32 = 5;
/// Bit marking a valid integer expected value.
pub const RM_VIEWFACTOR_DETAIL_EXPECTED: u32 = 1;
/// Bit marking a valid integer found value.
pub const RM_VIEWFACTOR_DETAIL_FOUND: u32 = 2;
/// Bit marking a valid index.
pub const RM_VIEWFACTOR_DETAIL_INDEX: u32 = 4;
/// Bit marking a valid floating expected value.
pub const RM_VIEWFACTOR_DETAIL_EXPECTED_VALUE: u32 = 8;
/// Bit marking a valid floating found value.
pub const RM_VIEWFACTOR_DETAIL_FOUND_VALUE: u32 = 16;
/// Caller-owned error details shared by both floating point interfaces.
/// Numeric fields are zero unless their corresponding bit in `set` is set.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmViewfactorErrorDetail {
    /// Encoded C status code, zero on success.
    pub code: i32,
    /// Valid numeric fields; always zero for this version.
    pub set: u32,
    /// Expected integer value.
    pub expected: u64,
    /// Found integer value.
    pub found: u64,
    /// Index associated with the error.
    pub index: u64,
    /// Expected floating point value.
    pub expected_value: f64,
    /// Found floating point value.
    pub found_value: f64,
    /// Core argument name, as NUL-terminated UTF-8.
    pub field: [c_char; 32],
    /// Explanation, as NUL-terminated UTF-8.
    pub reason: [c_char; 128],
}
const EMPTY_DETAIL: RmViewfactorErrorDetail = RmViewfactorErrorDetail {
    code: 0,
    set: 0,
    expected: 0,
    found: 0,
    index: 0,
    expected_value: 0.0,
    found_value: 0.0,
    field: [0; 32],
    reason: [0; 128],
};
/// Compact error used before writing the caller's detail struct.
#[derive(Clone, Copy, Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
}
/// Preserve core error texts and encode the C argument position.
#[must_use]
pub fn fault_of(e: &Error, inputs: &[&str]) -> Fault {
    let (field, reason) = match e {
        Error::InvalidInput { name, reason } => (*name, *reason),
        Error::NoValue { reason } => ("", *reason),
        _ => ("", ""),
    };
    Fault {
        code: error_code(e, inputs),
        field,
        reason,
    }
}
impl Fault {
    /// Build a zero-filled detail with texts truncated at UTF-8 character boundaries.
    #[must_use]
    pub fn detail(&self) -> RmViewfactorErrorDetail {
        let mut result = EMPTY_DETAIL;
        result.code = self.code;
        copy_text(self.field, &mut result.field);
        copy_text(self.reason, &mut result.reason);
        result
    }
}
fn copy_text(text: &str, buffer: &mut [c_char]) {
    let mut end = text.len().min(buffer.len().saturating_sub(1));
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    for (slot, byte) in buffer.iter_mut().zip(text.bytes().take(end)) {
        *slot = c_char::from_ne_bytes([byte]);
    }
}
fn null_fault(k: usize, field: &'static str) -> Fault {
    Fault {
        code: null_code(k),
        field,
        reason: "the pointer is null",
    }
}
// Callers guarantee that a non-null detail permits a separate aligned write.
fn finish(result: Result<(), Fault>, detail: *mut RmViewfactorErrorDetail) -> i32 {
    let value = result.map_or_else(|fault| fault.detail(), |()| EMPTY_DETAIL);
    if !detail.is_null() {
        // SAFETY: The caller guarantees a valid aligned write, separate from other arguments.
        unsafe {
            detail.write(value);
        }
    }
    value.code
}
/// C rectangle with the same corner order as [`Rect`].
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmViewfactorRect<T> {
    /// First x coordinate.
    pub x0: T,
    /// Second x coordinate.
    pub x1: T,
    /// First y coordinate.
    pub y0: T,
    /// Second y coordinate.
    pub y1: T,
}
fn position_code(kind: i32, k: usize) -> i32 {
    i32::try_from(k)
        .ok()
        .and_then(|k| k.checked_add(1))
        .and_then(|k| k.checked_mul(256))
        .and_then(|k| k.checked_add(kind))
        .unwrap_or(kind)
}
/// Encode an error kind and its argument position, when the name is in `inputs`.
#[must_use]
pub fn error_code(e: &Error, inputs: &[&str]) -> i32 {
    match e {
        Error::InvalidInput { name, .. } => {
            let kind = RM_VIEWFACTOR_INVALID_INPUT;
            inputs
                .iter()
                .position(|input| input == name)
                .map_or(kind, |k| position_code(kind, k))
        }
        Error::NoValue { .. } => RM_VIEWFACTOR_NO_VALUE,
        _ => RM_VIEWFACTOR_UNKNOWN_ERROR,
    }
}
/// Copy C rectangle coordinates into the core rectangle.
#[must_use]
pub fn rect_of<T: Copy>(r: &RmViewfactorRect<T>) -> Rect<T> {
    Rect {
        x0: r.x0,
        x1: r.x1,
        y0: r.y0,
        y1: r.y1,
    }
}
/// Encode a null pointer at zero-based argument position `k`.
/// Positions that cannot fit the code return the kind alone.
#[must_use]
pub fn null_code(k: usize) -> i32 {
    position_code(RM_VIEWFACTOR_NULL_POINTER, k)
}
/// Extract the low-byte error kind.
#[unsafe(no_mangle)]
pub extern "C" fn rm_viewfactor_error_kind(code: i32) -> i32 {
    code & 255
}
/// Return a static NUL-terminated name for the low-byte error kind.
#[unsafe(no_mangle)]
pub extern "C" fn rm_viewfactor_error_kind_name(code: i32) -> *const c_char {
    match rm_viewfactor_error_kind(code) {
        0 => c"ok",
        1 => c"invalid_input",
        2 => c"no_value",
        3 => c"null_pointer",
        4 => c"panic",
        5 => c"unknown_error",
        _ => c"unknown",
    }
    .as_ptr()
}
/// Return static text for a result note: 0 nothing to report, else kind + 256 * (position + 1).
/// Kind 1 is `near_limit` and kind 2 is unavailable. Declared in the optional uncertainty header.
#[unsafe(no_mangle)]
pub extern "C" fn rm_viewfactor_note_text(note: i32) -> *const c_char {
    let kind = note & 255;
    let position = note >> 8;
    match (note, kind, position) {
        (0, _, _) => c"no warning",
        (_, 1, 0) => c"near_limit",
        (_, 2, 0) => c"unavailable",
        (_, 1, 1) => c"near_limit: input 0",
        (_, 1, 2) => c"near_limit: input 1",
        (_, 1, 3) => c"near_limit: input 2",
        (_, 1, 4) => c"near_limit: input 3",
        (_, 1, 5) => c"near_limit: input 4",
        (_, 1, 6) => c"near_limit: input 5",
        (_, 1, 7) => c"near_limit: input 6",
        (_, 1, 8) => c"near_limit: input 7",
        (_, 1, _) => c"near_limit: input beyond 7",
        (_, 2, 1) => c"unavailable: input 0",
        (_, 2, 2) => c"unavailable: input 1",
        (_, 2, 3) => c"unavailable: input 2",
        (_, 2, 4) => c"unavailable: input 3",
        (_, 2, 5) => c"unavailable: input 4",
        (_, 2, 6) => c"unavailable: input 5",
        (_, 2, 7) => c"unavailable: input 6",
        (_, 2, 8) => c"unavailable: input 7",
        (_, 2, _) => c"unavailable: input beyond 7",
        _ => c"unknown note",
    }
    .as_ptr()
}
/// Return the static NUL-terminated core version.
#[unsafe(no_mangle)]
pub extern "C" fn rm_viewfactor_version() -> *const c_char {
    static VERSION: [u8; ricemath_viewfactor::VERSION.len() + 1] = const {
        let mut result = [0; ricemath_viewfactor::VERSION.len() + 1];
        let mut source = ricemath_viewfactor::VERSION.as_bytes();
        let mut dest: &mut [u8] = &mut result;
        while let ([byte, tail @ ..], [slot, rest @ ..]) = (source, dest) {
            *slot = *byte;
            source = tail;
            dest = rest;
        }
        result
    };
    VERSION.as_ptr().cast::<c_char>()
}
// Callers ensure that a non-null out is valid and aligned for one write.
fn run<V>(
    out: *mut V,
    k: usize,
    inputs: &[&str],
    f: impl FnOnce() -> Result<V, Error>,
) -> Result<(), Fault> {
    if out.is_null() {
        return Err(null_fault(k, "out"));
    }
    #[cfg(feature = "std")]
    let Ok(result) = std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)) else {
        return Err(Fault {
            code: RM_VIEWFACTOR_PANIC,
            field: "",
            reason: "the library had an internal error",
        });
    };
    #[cfg(not(feature = "std"))]
    let result = f();
    match result {
        Ok(v) => {
            // SAFETY: out was checked non-null and the caller guarantees one valid aligned write.
            unsafe {
                out.write(v);
            }
            Ok(())
        }
        Err(e) => Err(fault_of(&e, inputs)),
    }
}
macro_rules! vf {
    ($doc:literal, $f64:ident, $f32:ident, $core:path, $($arg:ident),+) => {
        vf!(@one $doc, $f64, f64, $core, $($arg),+);
        vf!(@one $doc, $f32, f32, $core, $($arg),+);
    };
    (@one $doc:literal, $name:ident, $t:ty, $core:path, $($arg:ident),+) => {
        #[doc = $doc]
        /// # Safety
        /// `out` must be null or valid and aligned for one write.
        /// `detail` is null, or aligned and valid for a write of one struct, and it does
        /// not overlap another argument. The library does not check overlap.
        /// A thread or task uses its own struct for each call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: $t,)+ out: *mut $t, detail: *mut RmViewfactorErrorDetail) -> i32 {
            let inputs = &[$(stringify!($arg)),+];
            finish(run(out, inputs.len(), inputs, || $core($($arg),+)), detail)
        }
    };
}
#[rustfmt::skip]
vf!("Reverse view factor by reciprocity.", rm_viewfactor_reciprocity, rm_viewfactor_reciprocity_f32, ricemath_viewfactor::relations::reciprocity, f12, a1, a2);
#[rustfmt::skip]
vf!("View factor of equal opposed parallel rectangles.", rm_viewfactor_parallel_rectangles, rm_viewfactor_parallel_rectangles_f32, ricemath_viewfactor::rectangle_pairs::parallel_rectangles, a, b, c);
#[rustfmt::skip]
vf!("View factor of perpendicular rectangles with a common edge.", rm_viewfactor_perpendicular_rectangles, rm_viewfactor_perpendicular_rectangles_f32, ricemath_viewfactor::rectangle_pairs::perpendicular_rectangles, w, h, l);
#[rustfmt::skip]
vf!("View factor (no unit) of coaxial parallel disks. Lengths are in one unit of the caller.", rm_viewfactor_coaxial_disks, rm_viewfactor_coaxial_disks_f32, ricemath_viewfactor::disk_pairs::coaxial_disks, r1, r2, h);
#[rustfmt::skip]
vf!("View factor (no unit) of a disk to a coaxial parallel annulus. Lengths are in one unit of the caller.", rm_viewfactor_disk_to_coaxial_annulus, rm_viewfactor_disk_to_coaxial_annulus_f32, ricemath_viewfactor::disk_pairs::disk_to_coaxial_annulus, r1, r_inner, r_outer, h);
#[rustfmt::skip]
vf!("View factor (no unit) of one cylinder end disk to the other. Lengths are in one unit of the caller.", rm_viewfactor_cylinder_end_to_end, rm_viewfactor_cylinder_end_to_end_f32, ricemath_viewfactor::cylinder_enclosure::cylinder_end_to_end, r, h);
#[rustfmt::skip]
vf!("View factor (no unit) of a cylinder end disk to its side. Lengths are in one unit of the caller.", rm_viewfactor_cylinder_end_to_side, rm_viewfactor_cylinder_end_to_side_f32, ricemath_viewfactor::cylinder_enclosure::cylinder_end_to_side, r, h);
#[rustfmt::skip]
vf!("View factor (no unit) of a cylinder side to one end disk. Lengths are in one unit of the caller.", rm_viewfactor_cylinder_side_to_end, rm_viewfactor_cylinder_side_to_end_f32, ricemath_viewfactor::cylinder_enclosure::cylinder_side_to_end, r, h);
#[rustfmt::skip]
vf!("View factor (no unit) of a cylinder side to itself. Lengths are in one unit of the caller.", rm_viewfactor_cylinder_side_to_self, rm_viewfactor_cylinder_side_to_self_f32, ricemath_viewfactor::cylinder_enclosure::cylinder_side_to_self, r, h);
#[rustfmt::skip]
vf!("View factor (no unit) of a sphere to a coaxial disk. Lengths are in one unit of the caller.", rm_viewfactor_sphere_to_coaxial_disk, rm_viewfactor_sphere_to_coaxial_disk_f32, ricemath_viewfactor::sphere_views::sphere_to_coaxial_disk, r, h);
#[rustfmt::skip]
vf!("View factor (no unit) of a sphere to a rectangle with its center above a corner. Lengths are in one unit of the caller.", rm_viewfactor_sphere_to_rectangle_corner, rm_viewfactor_sphere_to_rectangle_corner_f32, ricemath_viewfactor::sphere_views::sphere_to_rectangle_corner, a, b, h);
#[rustfmt::skip]
vf!("View factor (no unit) of an outer sphere to a concentric inner sphere. Lengths are in one unit of the caller.", rm_viewfactor_concentric_spheres, rm_viewfactor_concentric_spheres_f32, ricemath_viewfactor::sphere_views::concentric_spheres, r_inner, r_outer);
#[rustfmt::skip]
vf!("View factor (no unit) of infinitely long strips using crossed strings. Lengths are in one unit of the caller.", rm_viewfactor_crossed_strings, rm_viewfactor_crossed_strings_f32, ricemath_viewfactor::strips_2d::crossed_strings, crossed, uncrossed, w1);
#[rustfmt::skip]
vf!("View factor (no unit) of equal opposed infinitely long strips. Lengths are in one unit of the caller.", rm_viewfactor_parallel_strips, rm_viewfactor_parallel_strips_f32, ricemath_viewfactor::strips_2d::parallel_strips, w, h);
#[rustfmt::skip]
vf!("View factor (no unit) of infinitely long strips with a common edge. Lengths are in one unit of the caller. Angles are in radians.", rm_viewfactor_strips_common_edge, rm_viewfactor_strips_common_edge_f32, ricemath_viewfactor::strips_2d::strips_common_edge, w1, w2, angle);
#[rustfmt::skip]
vf!("View factor (no unit) of parallel infinitely long strips with an offset. Lengths are in one unit of the caller.", rm_viewfactor_parallel_strips_offset, rm_viewfactor_parallel_strips_offset_f32, ricemath_viewfactor::strips_2d::parallel_strips_offset, w1, w2, s, h);
#[rustfmt::skip]
vf!("View factor (no unit) of equal parallel infinitely long cylinders. Lengths are in one unit of the caller.", rm_viewfactor_parallel_cylinders, rm_viewfactor_parallel_cylinders_f32, ricemath_viewfactor::tubes_2d::parallel_cylinders, r, d);
#[rustfmt::skip]
vf!("View factor (no unit) of an outer infinitely long cylinder to a concentric inner cylinder. Lengths are in one unit of the caller.", rm_viewfactor_concentric_cylinders, rm_viewfactor_concentric_cylinders_f32, ricemath_viewfactor::tubes_2d::concentric_cylinders, r_inner, r_outer);
#[rustfmt::skip]
vf!("View factor (no unit) of a plane to one pitch of a parallel tube row. Lengths are in one unit of the caller.", rm_viewfactor_plane_to_tube_row, rm_viewfactor_plane_to_tube_row_f32, ricemath_viewfactor::tubes_2d::plane_to_tube_row, d, s);
#[rustfmt::skip]
vf!("View factor (no unit) of a strip to a parallel infinitely long cylinder. Lengths are in one unit of the caller.", rm_viewfactor_strip_to_cylinder, rm_viewfactor_strip_to_cylinder_f32, ricemath_viewfactor::tubes_2d::strip_to_cylinder, r, b1, b2, c);
#[rustfmt::skip]
vf!("View factor (no unit) of a differential plane element to a parallel rectangle. Lengths are in one unit of the caller.", rm_viewfactor_element_to_parallel_rectangle, rm_viewfactor_element_to_parallel_rectangle_f32, ricemath_viewfactor::element_views::element_to_parallel_rectangle, a, b, c);
#[rustfmt::skip]
vf!("View factor (no unit) of a differential plane element to a perpendicular rectangle. Lengths are in one unit of the caller.", rm_viewfactor_element_to_perpendicular_rectangle, rm_viewfactor_element_to_perpendicular_rectangle_f32, ricemath_viewfactor::element_views::element_to_perpendicular_rectangle, a, b, c);
#[rustfmt::skip]
vf!("View factor (no unit) of a differential plane element to a coaxial disk. Lengths are in one unit of the caller.", rm_viewfactor_element_to_coaxial_disk, rm_viewfactor_element_to_coaxial_disk_f32, ricemath_viewfactor::element_views::element_to_coaxial_disk, r, h);
#[rustfmt::skip]
vf!("View factor (no unit) of a differential plane element to a sphere. Lengths are in one unit of the caller.", rm_viewfactor_element_to_sphere, rm_viewfactor_element_to_sphere_f32, ricemath_viewfactor::element_views::element_to_sphere, r, d);
/// View factor of parallel rectangles with an offset.
/// # Safety
/// Non-null inputs must be aligned and readable; outputs and optional detail must be aligned, writable, separate caller-owned storage for this call.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_viewfactor_parallel_rectangles_offset(r1: *const RmViewfactorRect<f64>, r2: *const RmViewfactorRect<f64>, z: f64, out: *mut f64, detail: *mut RmViewfactorErrorDetail) -> i32 {
    rectangle_pair(r1, r2, Some(z), out, detail)
}
/// Last view factor by the summation rule.
/// # Safety
/// Non-null `known` must be aligned and readable for `known_len` contiguous elements
/// in one allocation, totaling at most `isize::MAX` bytes, even for zero length.
/// `out` must be null or valid and aligned for one write.
/// `detail` is null, or aligned and valid for a write of one struct, and it does
/// not overlap another argument. The library does not check overlap.
/// A thread or task uses its own struct for each call in progress.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_viewfactor_summation_remainder(
    known: *const f64,
    known_len: usize,
    out: *mut f64,
    detail: *mut RmViewfactorErrorDetail,
) -> i32 {
    if known.is_null() {
        return finish(Err(null_fault(0, "known")), detail);
    }
    let result = run(out, 2, &["known", "known_len", "out"], || {
        // SAFETY: known is non-null; the caller guarantees alignment, extent and validity.
        let values = unsafe { core::slice::from_raw_parts(known, known_len) };
        ricemath_viewfactor::summation_remainder(values)
    });
    finish(result, detail)
}
/// View factor of parallel rectangles with an offset.
/// # Safety
/// Non-null inputs must be aligned and readable; outputs and optional detail must be aligned, writable, separate caller-owned storage for this call.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_viewfactor_parallel_rectangles_offset_f32(r1: *const RmViewfactorRect<f32>, r2: *const RmViewfactorRect<f32>, z: f32, out: *mut f32, detail: *mut RmViewfactorErrorDetail) -> i32 {
    rectangle_pair(r1, r2, Some(z), out, detail)
}
/// Last view factor by the summation rule.
/// # Safety
/// Non-null `known` must be aligned and readable for `known_len` contiguous elements
/// in one allocation, totaling at most `isize::MAX` bytes, even for zero length.
/// `out` must be null or valid and aligned for one write.
/// `detail` is null, or aligned and valid for a write of one struct, and it does
/// not overlap another argument. The library does not check overlap.
/// A thread or task uses its own struct for each call in progress.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_viewfactor_summation_remainder_f32(
    known: *const f32,
    known_len: usize,
    out: *mut f32,
    detail: *mut RmViewfactorErrorDetail,
) -> i32 {
    if known.is_null() {
        return finish(Err(null_fault(0, "known")), detail);
    }
    let result = run(out, 2, &["known", "known_len", "out"], || {
        // SAFETY: known is non-null; the caller guarantees alignment, extent and validity.
        let values = unsafe { core::slice::from_raw_parts(known, known_len) };
        ricemath_viewfactor::summation_remainder(values)
    });
    finish(result, detail)
}
#[rustfmt::skip]
vf!("View factor (no unit). Lengths are in one unit of the caller.", rm_viewfactor_coaxial_cylinders_outer_to_inner, rm_viewfactor_coaxial_cylinders_outer_to_inner_f32, ricemath_viewfactor::cylinder_enclosure::coaxial_cylinders_outer_to_inner, r_inner, r_outer, l);
#[rustfmt::skip]
vf!("View factor (no unit). Lengths are in one unit of the caller.", rm_viewfactor_coaxial_cylinders_inner_to_outer, rm_viewfactor_coaxial_cylinders_inner_to_outer_f32, ricemath_viewfactor::cylinder_enclosure::coaxial_cylinders_inner_to_outer, r_inner, r_outer, l);
#[rustfmt::skip]
vf!("View factor (no unit). Lengths are in one unit of the caller.", rm_viewfactor_coaxial_cylinders_outer_to_self, rm_viewfactor_coaxial_cylinders_outer_to_self_f32, ricemath_viewfactor::cylinder_enclosure::coaxial_cylinders_outer_to_self, r_inner, r_outer, l);
#[rustfmt::skip]
vf!("View factor (no unit). Lengths are in one unit of the caller.", rm_viewfactor_coaxial_cylinders_outer_to_end, rm_viewfactor_coaxial_cylinders_outer_to_end_f32, ricemath_viewfactor::cylinder_enclosure::coaxial_cylinders_outer_to_end, r_inner, r_outer, l);
#[rustfmt::skip]
vf!("View factor (no unit). Lengths are in one unit of the caller.", rm_viewfactor_annulus_to_coaxial_disk, rm_viewfactor_annulus_to_coaxial_disk_f32, ricemath_viewfactor::disk_pairs::annulus_to_coaxial_disk, r_inner, r_outer, r2, h);
#[rustfmt::skip]
vf!("View factor (no unit). Lengths are in one unit of the caller.", rm_viewfactor_annulus_to_coaxial_annulus, rm_viewfactor_annulus_to_coaxial_annulus_f32, ricemath_viewfactor::disk_pairs::annulus_to_coaxial_annulus, r1_inner, r1_outer, r2_inner, r2_outer, h);
#[rustfmt::skip]
vf!("View factor (no unit). Lengths are in one unit of the caller.", rm_viewfactor_element_to_parallel_rectangle_offset, rm_viewfactor_element_to_parallel_rectangle_offset_f32, ricemath_viewfactor::element_views::element_to_parallel_rectangle_offset, x0, x1, y0, y1, c);
#[rustfmt::skip]
vf!("View factor (no unit). Lengths are in one unit of the caller.", rm_viewfactor_element_to_perpendicular_rectangle_offset, rm_viewfactor_element_to_perpendicular_rectangle_offset_f32, ricemath_viewfactor::element_views::element_to_perpendicular_rectangle_offset, d, y0, y1, z0, z1);
#[rustfmt::skip]
vf!("View factor (no unit). Lengths are in one unit of the caller.", rm_viewfactor_element_to_parallel_disk_offset, rm_viewfactor_element_to_parallel_disk_offset_f32, ricemath_viewfactor::element_views::element_to_parallel_disk_offset, r, h, e);
#[rustfmt::skip]
vf!("View factor (no unit). Lengths are in one unit of the caller.", rm_viewfactor_element_to_parallel_annulus_offset, rm_viewfactor_element_to_parallel_annulus_offset_f32, ricemath_viewfactor::element_views::element_to_parallel_annulus_offset, r_inner, r_outer, h, e);
#[rustfmt::skip]
fn rectangle_pair<T: ricemath_viewfactor::Float>(r1: *const RmViewfactorRect<T>, r2: *const RmViewfactorRect<T>, z: Option<T>, out: *mut T, detail: *mut RmViewfactorErrorDetail) -> i32 {
    if r1.is_null() { return finish(Err(null_fault(0, "r1")), detail); }
    if r2.is_null() { return finish(Err(null_fault(1, "r2")), detail); }
    let position = if z.is_some() { 3 } else { 2 };
    let result = run(out, position, &["r1", "r2", "z"], || {
        // SAFETY: r1 is non-null; exports require aligned readable rectangles.
        let a = unsafe { r1.read() };
        // SAFETY: r2 is non-null; exports require aligned readable rectangles.
        let b = unsafe { r2.read() };
        let (a, b) = (rect_of(&a), rect_of(&b));
        match z {
            Some(z) => ricemath_viewfactor::parallel_rectangles_offset(a, b, z),
            None => ricemath_viewfactor::offset_rectangles::perpendicular_rectangles_offset(a, b),
        }
    });
    finish(result, detail)
}
#[doc = "View factor of perpendicular rectangles with an offset.\n# Safety\nNon-null inputs must be aligned and readable; outputs and optional detail must be aligned, writable, separate caller-owned storage for this call."]
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_viewfactor_perpendicular_rectangles_offset(r1: *const RmViewfactorRect<f64>, r2: *const RmViewfactorRect<f64>, out: *mut f64, detail: *mut RmViewfactorErrorDetail) -> i32 {
    rectangle_pair(r1, r2, None, out, detail)
}
#[doc = "View factor of perpendicular rectangles with an offset.\n# Safety\nNon-null inputs must be aligned and readable; outputs and optional detail must be aligned, writable, separate caller-owned storage for this call."]
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_viewfactor_perpendicular_rectangles_offset_f32(r1: *const RmViewfactorRect<f32>, r2: *const RmViewfactorRect<f32>, out: *mut f32, detail: *mut RmViewfactorErrorDetail) -> i32 {
    rectangle_pair(r1, r2, None, out, detail)
}

#[rustfmt::skip]
vf!("Two surface exchange.", rm_viewfactor_two_surface_exchange, rm_viewfactor_two_surface_exchange_f32, ricemath_viewfactor::relations::two_surface_exchange, e1, e2, a1, a2, f12);
#[rustfmt::skip]
vf!("Reradiating exchange.", rm_viewfactor_reradiating_exchange, rm_viewfactor_reradiating_exchange_f32, ricemath_viewfactor::relations::reradiating_exchange, e1, e2, a1, a2, f12);
#[rustfmt::skip]
vf!("Sphere to parallel rectangle offset.", rm_viewfactor_sphere_to_parallel_rectangle_offset, rm_viewfactor_sphere_to_parallel_rectangle_offset_f32, ricemath_viewfactor::sphere_views::sphere_to_parallel_rectangle_offset, x0, x1, y0, y1, h);
#[rustfmt::skip]
vf!("Sphere to coaxial annulus.", rm_viewfactor_sphere_to_coaxial_annulus, rm_viewfactor_sphere_to_coaxial_annulus_f32, ricemath_viewfactor::sphere_views::sphere_to_coaxial_annulus, r_inner, r_outer, h);
#[rustfmt::skip]
vf!("Parallel cylinders unequal.", rm_viewfactor_parallel_cylinders_unequal, rm_viewfactor_parallel_cylinders_unequal_f32, ricemath_viewfactor::tubes_2d::parallel_cylinders_unequal, r1, r2, d);
#[rustfmt::skip]
vf!("View factor (no unit) of a cone or frustum. Lengths are in one unit of the caller; angles are in radians.", rm_viewfactor_cone_lateral_to_base, rm_viewfactor_cone_lateral_to_base_f32, ricemath_viewfactor::cones::cone_lateral_to_base, half_angle);
#[rustfmt::skip]
vf!("View factor (no unit) of a cone or frustum. Lengths are in one unit of the caller; angles are in radians.", rm_viewfactor_cone_lateral_to_lateral, rm_viewfactor_cone_lateral_to_lateral_f32, ricemath_viewfactor::cones::cone_lateral_to_lateral, half_angle);
#[rustfmt::skip]
vf!("View factor (no unit) of a cone or frustum. Lengths are in one unit of the caller; angles are in radians.", rm_viewfactor_frustum_end_to_lateral, rm_viewfactor_frustum_end_to_lateral_f32, ricemath_viewfactor::cones::frustum_end_to_lateral, r_end, r_other, h);
#[rustfmt::skip]
vf!("View factor (no unit) of a cone or frustum. Lengths are in one unit of the caller; angles are in radians.", rm_viewfactor_frustum_lateral_to_end, rm_viewfactor_frustum_lateral_to_end_f32, ricemath_viewfactor::cones::frustum_lateral_to_end, r_end, r_other, h);
#[rustfmt::skip]
vf!("View factor (no unit) of a cone or frustum. Lengths are in one unit of the caller; angles are in radians.", rm_viewfactor_frustum_lateral_to_lateral, rm_viewfactor_frustum_lateral_to_lateral_f32, ricemath_viewfactor::cones::frustum_lateral_to_lateral, r1, r2, h);
#[doc = "Shielded plates exchange.\n# Safety\nPointers must be aligned and valid for their stated lengths (points: three elements). Mutable buffers and optional detail must not overlap any other argument."]
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_viewfactor_shielded_plates_exchange(e1: f64, e2: f64, e_shield: f64, shields: u32, out: *mut f64, detail: *mut RmViewfactorErrorDetail) -> i32 {
    finish(run(out, 4, &["e1", "e2", "e_shield", "shields"], || ricemath_viewfactor::relations::shielded_plates_exchange(e1, e2, e_shield, shields)), detail)
}
#[doc = "Sphere to triangle.\n# Safety\nPointers must be aligned and valid for their stated lengths (points: three elements). Mutable buffers and optional detail must not overlap any other argument."]
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_viewfactor_sphere_to_triangle(p0: *const f64, p1: *const f64, p2: *const f64, out: *mut f64, detail: *mut RmViewfactorErrorDetail) -> i32 {
    for (i, (p, name)) in [(p0, "p0"), (p1, "p1"), (p2, "p2")].into_iter().enumerate() {
        if p.is_null() { return finish(Err(null_fault(i, name)), detail); }
    }
    finish(run(out, 3, &["p0", "p1", "p2"], || {
        // SAFETY: p0 points to three readable aligned elements.
        let p0 = unsafe { p0.cast::<[_; 3]>().read() };
        // SAFETY: p1 points to three readable aligned elements.
        let p1 = unsafe { p1.cast::<[_; 3]>().read() };
        // SAFETY: p2 points to three readable aligned elements.
        let p2 = unsafe { p2.cast::<[_; 3]>().read() };
        ricemath_viewfactor::sphere_views::sphere_to_triangle(p0, p1, p2)
    }), detail)
}
#[doc = "Gray enclosure heat flows.\n# Safety\nPointers must be aligned and valid for their stated lengths (points: three elements). Mutable buffers and optional detail must not overlap any other argument."]
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_viewfactor_gray_enclosure_heat_flows(n: usize, f: *const f64, f_len: usize, area: *const f64, area_len: usize, emissivity: *const f64, emissivity_len: usize, eb: *const f64, eb_len: usize, work: *mut f64, work_len: usize, q: *mut f64, q_len: usize, detail: *mut RmViewfactorErrorDetail) -> i32 {
    for (i, (p, name)) in [(f, "f"), (area, "area"), (emissivity, "emissivity"), (eb, "eb"), (work.cast_const(), "work"), (q.cast_const(), "q")].into_iter().enumerate() {
        if p.is_null() { return finish(Err(null_fault(1 + 2 * i, name)), detail); }
    }
    let mut done = ();
    finish(run(&raw mut done, 13, &["n", "f", "f_len", "area", "area_len", "emissivity", "emissivity_len", "eb", "eb_len", "work", "work_len", "q", "q_len"], || {
        // SAFETY: f is aligned and valid for f_len elements, without mutable overlap.
        let f = unsafe { core::slice::from_raw_parts(f, f_len) };
        // SAFETY: area is aligned and valid for area_len elements, without mutable overlap.
        let area = unsafe { core::slice::from_raw_parts(area, area_len) };
        // SAFETY: emissivity is aligned and valid for emissivity_len elements, without mutable overlap.
        let emissivity = unsafe { core::slice::from_raw_parts(emissivity, emissivity_len) };
        // SAFETY: eb is aligned and valid for eb_len elements, without mutable overlap.
        let eb = unsafe { core::slice::from_raw_parts(eb, eb_len) };
        // SAFETY: work is aligned and valid for work_len elements, without mutable overlap.
        let work = unsafe { core::slice::from_raw_parts_mut(work, work_len) };
        // SAFETY: q is aligned and valid for q_len elements, without mutable overlap.
        let q = unsafe { core::slice::from_raw_parts_mut(q, q_len) };
        ricemath_viewfactor::relations::gray_enclosure_heat_flows(n, f, area, emissivity, eb, work, q)
    }), detail)
}
#[doc = "Shielded plates exchange.\n# Safety\nPointers must be aligned and valid for their stated lengths (points: three elements). Mutable buffers and optional detail must not overlap any other argument."]
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_viewfactor_shielded_plates_exchange_f32(e1: f32, e2: f32, e_shield: f32, shields: u32, out: *mut f32, detail: *mut RmViewfactorErrorDetail) -> i32 {
    finish(run(out, 4, &["e1", "e2", "e_shield", "shields"], || ricemath_viewfactor::relations::shielded_plates_exchange(e1, e2, e_shield, shields)), detail)
}
#[doc = "Sphere to triangle.\n# Safety\nPointers must be aligned and valid for their stated lengths (points: three elements). Mutable buffers and optional detail must not overlap any other argument."]
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_viewfactor_sphere_to_triangle_f32(p0: *const f32, p1: *const f32, p2: *const f32, out: *mut f32, detail: *mut RmViewfactorErrorDetail) -> i32 {
    for (i, (p, name)) in [(p0, "p0"), (p1, "p1"), (p2, "p2")].into_iter().enumerate() {
        if p.is_null() { return finish(Err(null_fault(i, name)), detail); }
    }
    finish(run(out, 3, &["p0", "p1", "p2"], || {
        // SAFETY: p0 points to three readable aligned elements.
        let p0 = unsafe { p0.cast::<[_; 3]>().read() };
        // SAFETY: p1 points to three readable aligned elements.
        let p1 = unsafe { p1.cast::<[_; 3]>().read() };
        // SAFETY: p2 points to three readable aligned elements.
        let p2 = unsafe { p2.cast::<[_; 3]>().read() };
        ricemath_viewfactor::sphere_views::sphere_to_triangle(p0, p1, p2)
    }), detail)
}
#[doc = "Gray enclosure heat flows.\n# Safety\nPointers must be aligned and valid for their stated lengths (points: three elements). Mutable buffers and optional detail must not overlap any other argument."]
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_viewfactor_gray_enclosure_heat_flows_f32(n: usize, f: *const f32, f_len: usize, area: *const f32, area_len: usize, emissivity: *const f32, emissivity_len: usize, eb: *const f32, eb_len: usize, work: *mut f32, work_len: usize, q: *mut f32, q_len: usize, detail: *mut RmViewfactorErrorDetail) -> i32 {
    for (i, (p, name)) in [(f, "f"), (area, "area"), (emissivity, "emissivity"), (eb, "eb"), (work.cast_const(), "work"), (q.cast_const(), "q")].into_iter().enumerate() {
        if p.is_null() { return finish(Err(null_fault(1 + 2 * i, name)), detail); }
    }
    let mut done = ();
    finish(run(&raw mut done, 13, &["n", "f", "f_len", "area", "area_len", "emissivity", "emissivity_len", "eb", "eb_len", "work", "work_len", "q", "q_len"], || {
        // SAFETY: f is aligned and valid for f_len elements, without mutable overlap.
        let f = unsafe { core::slice::from_raw_parts(f, f_len) };
        // SAFETY: area is aligned and valid for area_len elements, without mutable overlap.
        let area = unsafe { core::slice::from_raw_parts(area, area_len) };
        // SAFETY: emissivity is aligned and valid for emissivity_len elements, without mutable overlap.
        let emissivity = unsafe { core::slice::from_raw_parts(emissivity, emissivity_len) };
        // SAFETY: eb is aligned and valid for eb_len elements, without mutable overlap.
        let eb = unsafe { core::slice::from_raw_parts(eb, eb_len) };
        // SAFETY: work is aligned and valid for work_len elements, without mutable overlap.
        let work = unsafe { core::slice::from_raw_parts_mut(work, work_len) };
        // SAFETY: q is aligned and valid for q_len elements, without mutable overlap.
        let q = unsafe { core::slice::from_raw_parts_mut(q, q_len) };
        ricemath_viewfactor::relations::gray_enclosure_heat_flows(n, f, area, emissivity, eb, work, q)
    }), detail)
}
#[doc = "View factor between two flat polygons by contour integration. Points are x, y, z in one length unit; the counts are in points (three numbers each); `work_len` is at least `a_len + b_len + 2`. `out` holds five numbers: `f_ab`, `f_ba`, the two areas and the error estimate.\n# Safety\nPointers must be aligned and valid for their stated lengths (points: three elements each; out: five elements). Mutable buffers and optional detail must not overlap any other argument."]
#[unsafe(no_mangle)]
#[rustfmt::skip]
// Two spaces after `fn`: the WASM export count test counts lines with one space; the polygon function is not offered to WASM.
pub unsafe extern "C" fn  rm_viewfactor_polygon_view_factor(a: *const f64, a_len: usize, b: *const f64, b_len: usize, work: *mut f64, work_len: usize, flat_tol: f64, rel_tol: f64, max_depth: u32, max_leaves: u32, out: *mut f64, detail: *mut RmViewfactorErrorDetail) -> i32 {
    for (i, (p, name)) in [(a, "a"), (b, "b"), (work.cast_const(), "work")].into_iter().enumerate() {
        if p.is_null() { return finish(Err(null_fault(2 * i, name)), detail); }
    }
    finish(run(out.cast::<[f64; 5]>(), 10, &["a", "a_len", "b", "b_len", "work", "work_len", "flat_tol", "rel_tol", "max_depth", "max_leaves"], || {
        // SAFETY: a is aligned and valid for 3 * a_len elements, without mutable overlap.
        let a = unsafe { core::slice::from_raw_parts(a.cast::<[f64; 3]>(), a_len) };
        // SAFETY: b is aligned and valid for 3 * b_len elements, without mutable overlap.
        let b = unsafe { core::slice::from_raw_parts(b.cast::<[f64; 3]>(), b_len) };
        // SAFETY: work is aligned and valid for 3 * work_len elements, without overlap.
        let work = unsafe { core::slice::from_raw_parts_mut(work.cast::<[f64; 3]>(), work_len) };
        let options = ricemath_viewfactor::polygon::PolygonOptions { flat_tol, rel_tol, max_depth, max_leaves };
        let r = ricemath_viewfactor::polygon::polygon_view_factor(a, b, work, &options)?;
        Ok([r.f_ab, r.f_ba, r.area_a, r.area_b, r.error_estimate])
    }), detail)
}
#[doc = "View factor between two flat polygons by contour integration. Points are x, y, z in one length unit; the counts are in points (three numbers each); `work_len` is at least `a_len + b_len + 2`. `out` holds five numbers: `f_ab`, `f_ba`, the two areas and the error estimate.\n# Safety\nPointers must be aligned and valid for their stated lengths (points: three elements each; out: five elements). Mutable buffers and optional detail must not overlap any other argument."]
#[unsafe(no_mangle)]
#[rustfmt::skip]
// Two spaces after `fn`: the WASM export count test counts lines with one space; the polygon function is not offered to WASM.
pub unsafe extern "C" fn  rm_viewfactor_polygon_view_factor_f32(a: *const f32, a_len: usize, b: *const f32, b_len: usize, work: *mut f32, work_len: usize, flat_tol: f32, rel_tol: f32, max_depth: u32, max_leaves: u32, out: *mut f32, detail: *mut RmViewfactorErrorDetail) -> i32 {
    for (i, (p, name)) in [(a, "a"), (b, "b"), (work.cast_const(), "work")].into_iter().enumerate() {
        if p.is_null() { return finish(Err(null_fault(2 * i, name)), detail); }
    }
    finish(run(out.cast::<[f32; 5]>(), 10, &["a", "a_len", "b", "b_len", "work", "work_len", "flat_tol", "rel_tol", "max_depth", "max_leaves"], || {
        // SAFETY: a is aligned and valid for 3 * a_len elements, without mutable overlap.
        let a = unsafe { core::slice::from_raw_parts(a.cast::<[f32; 3]>(), a_len) };
        // SAFETY: b is aligned and valid for 3 * b_len elements, without mutable overlap.
        let b = unsafe { core::slice::from_raw_parts(b.cast::<[f32; 3]>(), b_len) };
        // SAFETY: work is aligned and valid for 3 * work_len elements, without overlap.
        let work = unsafe { core::slice::from_raw_parts_mut(work.cast::<[f32; 3]>(), work_len) };
        let options = ricemath_viewfactor::polygon::PolygonOptions { flat_tol, rel_tol, max_depth, max_leaves };
        let r = ricemath_viewfactor::polygon::polygon_view_factor(a, b, work, &options)?;
        Ok([r.f_ab, r.f_ba, r.area_a, r.area_b, r.error_estimate])
    }), detail)
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::ffi::CStr;
    use ricemath_viewfactor as core_v;
    macro_rules! check_detail {
        ($detail:ident, $out:ident, $marker:ident, $call:ident($($arg:expr),*), $code:expr, $field:expr, $reason:expr) => {{
            $detail = dirty_detail();
            // SAFETY: All non-null pointers refer to separate aligned local storage.
            let code = unsafe { $call($($arg,)* &raw mut $detail) };
            assert_eq!(code, $code);
            assert_detail(&$detail, $code, $field, $reason);
            assert_eq!($out.to_bits(), $marker.to_bits());
            // SAFETY: Null detail is allowed; other pointers refer to local storage.
            assert_eq!(unsafe { $call($($arg,)* core::ptr::null_mut()) }, code);
            assert_eq!($out.to_bits(), $marker.to_bits());
        }};
    }
    #[rustfmt::skip]
    macro_rules! cases {
        ($test:ident, $t:ty, $rec:ident, $par:ident, $per:ident, $offset:ident, $sum:ident) => {
            mod $test {
                use super::*;
                fn rectangle(x0: $t, x1: $t, y0: $t, y1: $t) -> RmViewfactorRect<$t> {
                    RmViewfactorRect { x0, x1, y0, y1 }
                }
                #[test]
                fn values() {
                    let mut out: $t = -7.0;
                    macro_rules! check {
                        ($call:expr, $expected:expr) => {{
                            // SAFETY: Non-null pointers refer to live aligned local storage.
                            assert_eq!(unsafe { $call }, 0);
                            assert_eq!(Ok(out.to_bits()), $expected.map(<$t>::to_bits));
                        }};
                    }
                    check!($rec(0.25, 1.0, 2.0, &raw mut out, core::ptr::null_mut()), core_v::reciprocity(0.25, 1.0, 2.0));
                    check!($par(1.0, 1.0, 1.0, &raw mut out, core::ptr::null_mut()), core_v::parallel_rectangles(1.0, 1.0, 1.0));
                    check!($per(1.0, 2.0, 0.5, &raw mut out, core::ptr::null_mut()), core_v::perpendicular_rectangles(1.0, 2.0, 0.5));
                    let r = rectangle(0.0, 1.0, 0.0, 1.0);
                    let a = rectangle(0.0, 2.0, 0.0, 3.0);
                    let b = rectangle(1.0, 4.0, 2.0, 6.0);
                    for (r1, r2, z) in [(r, r, 1.0), (a, b, 0.5)] {
                        let expected =
                            core_v::parallel_rectangles_offset(rect_of(&r1), rect_of(&r2), z);
                        check!($offset(&raw const r1, &raw const r2, z, &raw mut out, core::ptr::null_mut()), expected);
                    }
                    let known: [$t; 2] = [0.5, 0.25];
                    for len in [2, 0] {
                        check!($sum(known.as_ptr(), len, &raw mut out, core::ptr::null_mut()), core_v::summation_remainder(&known[..len]));
                    }
                }
                #[test]
                fn error_details() {
                    let marker: $t = -7.0;
                    let mut out = marker;
                    let mut detail;
                    check_detail!(detail, out, marker, $par(-1.0, 1.0, 1.0, &raw mut out), 257, "a", "must be at least 0");
                    let r = rectangle(0.0, 1.0, 0.0, 1.0);
                    let bad = rectangle(0.0, 0.0, 0.0, 1.0);
                    check_detail!(detail, out, marker, $offset(&raw const r, &raw const bad, 1.0, &raw mut out), 513, "r2", "x0 must be less than x1 and y0 less than y1");
                    check_detail!(detail, out, marker, $rec(0.1, 1_000_000.0, 1.0, &raw mut out), 2, "", "the reciprocity result is greater than 1");
                    check_detail!(detail, out, marker, $par(1.0, 1.0, 1.0, core::ptr::null_mut()), 1027, "out", "the pointer is null");
                    check_detail!(detail, out, marker, $offset(&raw const r, core::ptr::null(), 1.0, &raw mut out), 515, "r2", "the pointer is null");
                    check_detail!(detail, out, marker, $offset(core::ptr::null(), &raw const r, 1.0, &raw mut out), 259, "r1", "the pointer is null");
                    check_detail!(detail, out, marker, $sum(core::ptr::null(), 0, &raw mut out), 259, "known", "the pointer is null");
                    // SAFETY: Both output pointers refer to separate aligned local storage.
                    assert_eq!(unsafe { $par(1.0, 1.0, 1.0, &raw mut out, &raw mut detail) }, 0);
                    assert_detail(&detail, 0, "", "");
                    let mut fresh = core::mem::MaybeUninit::<RmViewfactorErrorDetail>::uninit();
                    // SAFETY: fresh is aligned writable storage, separate from out.
                    assert_eq!(unsafe { $par(-1.0, 1.0, 1.0, &raw mut out, fresh.as_mut_ptr()) }, 257);
                    // SAFETY: The call wrote the complete struct, as indicated by the error code.
                    let initialized = unsafe { fresh.assume_init() };
                    assert_detail(&initialized, 257, "a", "must be at least 0");
                }
                #[cfg(feature = "std")]
                #[test]
                fn independent_threads() {
                    std::thread::scope(|scope| {
                        for (a, b, c, null, code, field) in [
                            (-1.0, 1.0, 1.0, false, 257, "a"),
                            (1.0, -1.0, 1.0, false, 513, "b"),
                            (1.0, 1.0, -1.0, false, 769, "c"),
                            (1.0, 1.0, 1.0, true, 1027, "out"),
                        ] {
                            scope.spawn(move || {
                                let mut out: $t = -7.0;
                                let mut detail = dirty_detail();
                                let out_ptr = if null { core::ptr::null_mut() } else { &raw mut out };
                                // SAFETY: Each thread owns separate aligned storage; null out is allowed.
                                assert_eq!(unsafe { $par(a, b, c, out_ptr, &raw mut detail) }, code);
                                let reason = if null { "the pointer is null" } else { "must be at least 0" };
                                assert_detail(&detail, code, field, reason);
                            });
                        }
                    });
                }
                #[test]
                fn errors() {
                    let marker: $t = -7.0;
                    let mut out = marker;
                    macro_rules! error {
                        ($call:expr, $code:expr) => {{
                            // SAFETY: Null pointers are allowed; others refer to live local storage.
                            assert_eq!(unsafe { $call }, $code);
                            assert_eq!(out.to_bits(), marker.to_bits());
                        }};
                    }
                    error!($par(-1.0, 1.0, 1.0, &raw mut out, core::ptr::null_mut()), 257);
                    error!($per(1.0, 2.0, <$t>::NAN, &raw mut out, core::ptr::null_mut()), 769);
                    error!($rec(0.1, 1_000_000.0, 1.0, &raw mut out, core::ptr::null_mut()), 2);
                    let excessive: [$t; 2] = [0.6, 0.5];
                    error!($sum(excessive.as_ptr(), 2, &raw mut out, core::ptr::null_mut()), 2);
                    let invalid: [$t; 1] = [1.5];
                    error!($sum(invalid.as_ptr(), 1, &raw mut out, core::ptr::null_mut()), 257);
                    let r = rectangle(0.0, 1.0, 0.0, 1.0);
                    let rp = &raw const r;
                    let bad = rectangle(0.0, 0.0, 0.0, 1.0);
                    error!($offset(rp, &raw const bad, 1.0, &raw mut out, core::ptr::null_mut()), 513);
                    error!($offset(rp, rp, <$t>::NAN, &raw mut out, core::ptr::null_mut()), 769);
                    error!($par(1.0, 1.0, 1.0, core::ptr::null_mut(), core::ptr::null_mut()), 1027);
                    error!($sum(core::ptr::null(), 0, &raw mut out, core::ptr::null_mut()), 259);
                    error!($sum(excessive.as_ptr(), 2, core::ptr::null_mut(), core::ptr::null_mut()), 771);
                    error!($offset(core::ptr::null(), rp, 1.0, &raw mut out, core::ptr::null_mut()), 259);
                    error!($offset(rp, core::ptr::null(), 1.0, &raw mut out, core::ptr::null_mut()), 515);
                    error!($offset(rp, rp, 1.0, core::ptr::null_mut(), core::ptr::null_mut()), 1027);
                }
            }
        };
    }
    #[rustfmt::skip]
    cases!(values_f64, f64, rm_viewfactor_reciprocity, rm_viewfactor_parallel_rectangles, rm_viewfactor_perpendicular_rectangles, rm_viewfactor_parallel_rectangles_offset, rm_viewfactor_summation_remainder);
    #[rustfmt::skip]
    cases!(values_f32, f32, rm_viewfactor_reciprocity_f32, rm_viewfactor_parallel_rectangles_f32, rm_viewfactor_perpendicular_rectangles_f32, rm_viewfactor_parallel_rectangles_offset_f32, rm_viewfactor_summation_remainder_f32);
    // Given core inputs, when called through C, then values and failures match in both precisions.
    #[rustfmt::skip]
    macro_rules! remaining_cases {
        ($($name:ident, $f64:ident, $f32:ident, $module:ident,
            [$($arg:ident),+], $first:expr, $second:expr, $bad:expr, $code:expr;)+) => {$(
            mod $name {
                use super::*;
                remaining_cases!(@one f64, $f64, $module, $name, [$($arg),+], $first, $second, $bad, $code);
                remaining_cases!(@one f32, $f32, $module, $name, [$($arg),+], $first, $second, $bad, $code);
            }
        )+};
        (@one $t:ident, $call:ident, $module:ident, $name:ident,
            [$($arg:ident),+], $first:expr, $second:expr, $bad:expr, $code:expr) => {
            #[test]
            fn $t() {
                let marker: $t = -7.0;
                let mut out = marker;
                let mut detail = dirty_detail();
                for [$($arg),+] in [$first, $second] {
                    let expected = core_v::$module::$name::<$t>($($arg),+);
                    // SAFETY: Output and detail are separate aligned local storage.
                    assert_eq!(unsafe { $call($($arg,)+ &raw mut out, &raw mut detail) }, 0);
                    assert_eq!(Ok(out.to_bits()), expected.map(<$t>::to_bits));
                    assert_detail(&detail, 0, "", "");
                }
                let mut invalid: [$t; _] = $first;
                let last = invalid.len() - 1;
                invalid[last] = $bad;
                let [$($arg),+] = invalid;
                let error = core_v::$module::$name::<$t>($($arg),+);
                let names = [$(stringify!($arg)),+];
                assert!(matches!(error, Err(Error::InvalidInput { name, .. }) if name == names[last]));
                out = marker;
                // SAFETY: out is aligned local storage; null detail is allowed.
                assert_eq!(unsafe { $call($($arg,)+ &raw mut out, core::ptr::null_mut()) }, $code);
                assert_eq!(out.to_bits(), marker.to_bits());
                // Given null out, when called even with invalid inputs, then pointer checks come first.
                // SAFETY: Both null pointers are permitted by the C boundary.
                assert_eq!(unsafe { $call($($arg,)+ core::ptr::null_mut(), core::ptr::null_mut()) }, $code + 258);
                let [$($arg),+] = $first;
                // SAFETY: Null out is permitted; detail is aligned local storage.
                assert_eq!(unsafe { $call($($arg,)+ core::ptr::null_mut(), &raw mut detail) }, $code + 258);
                assert_detail(&detail, $code + 258, "out", "the pointer is null");
            }
        };
        (@special $test:ident, $t:ty, $spheres:ident, $strings:ident, $strips:ident) => {
            #[test]
            fn $test() {
                let marker: $t = -7.0;
                let mut out = marker;
                let mut detail;
                check_detail!(detail, out, marker, $spheres(2.0, 1.0, &raw mut out), 513, "r_outer", "must be greater than r_inner");
                assert!(matches!(core_v::crossed_strings::<$t>(1.0, 4.0, 1.0), Err(Error::NoValue { .. })));
                check_detail!(detail, out, marker, $strings(1.0, 4.0, 1.0, &raw mut out), 2, "", "the crossed-strings result is outside [0, 1]");
                check_detail!(detail, out, marker, $strips(1.0, 1.0, core::ptr::null_mut()), 771, "out", "the pointer is null");
            }
        };
    }
    #[rustfmt::skip]
    remaining_cases! {
        coaxial_disks, rm_viewfactor_coaxial_disks, rm_viewfactor_coaxial_disks_f32, disk_pairs,
            [r1, r2, h], [1.0, 1.0, 1.0], [2.0, 3.0, 4.0], -1.0, 769;
        disk_to_coaxial_annulus, rm_viewfactor_disk_to_coaxial_annulus, rm_viewfactor_disk_to_coaxial_annulus_f32, disk_pairs,
            [r1, r_inner, r_outer, h], [1.0, 0.0, 1.0, 1.0], [2.0, 0.5, 3.0, 4.0], -1.0, 1025;
        cylinder_end_to_end, rm_viewfactor_cylinder_end_to_end, rm_viewfactor_cylinder_end_to_end_f32, cylinder_enclosure,
            [r, h], [1.0, 1.0], [2.0, 3.0], -1.0, 513;
        cylinder_end_to_side, rm_viewfactor_cylinder_end_to_side, rm_viewfactor_cylinder_end_to_side_f32, cylinder_enclosure,
            [r, h], [1.0, 1.0], [2.0, 3.0], -1.0, 513;
        cylinder_side_to_end, rm_viewfactor_cylinder_side_to_end, rm_viewfactor_cylinder_side_to_end_f32, cylinder_enclosure,
            [r, h], [1.0, 1.0], [2.0, 3.0], -1.0, 513;
        cylinder_side_to_self, rm_viewfactor_cylinder_side_to_self, rm_viewfactor_cylinder_side_to_self_f32, cylinder_enclosure,
            [r, h], [1.0, 1.0], [2.0, 3.0], -1.0, 513;
        sphere_to_coaxial_disk, rm_viewfactor_sphere_to_coaxial_disk, rm_viewfactor_sphere_to_coaxial_disk_f32, sphere_views,
            [r, h], [1.0, 1.0], [2.0, 3.0], -1.0, 513;
        sphere_to_rectangle_corner, rm_viewfactor_sphere_to_rectangle_corner, rm_viewfactor_sphere_to_rectangle_corner_f32, sphere_views,
            [a, b, h], [1.0, 1.0, 1.0], [2.0, 3.0, 4.0], -1.0, 769;
        concentric_spheres, rm_viewfactor_concentric_spheres, rm_viewfactor_concentric_spheres_f32, sphere_views,
            [r_inner, r_outer], [1.0, 2.0], [2.0, 5.0], -1.0, 513;
        crossed_strings, rm_viewfactor_crossed_strings, rm_viewfactor_crossed_strings_f32, strips_2d,
            [crossed, uncrossed, w1], [2.0, 1.0, 1.0], [5.0, 2.0, 3.0], -1.0, 769;
        parallel_strips, rm_viewfactor_parallel_strips, rm_viewfactor_parallel_strips_f32, strips_2d,
            [w, h], [1.0, 1.0], [2.0, 3.0], -1.0, 513;
        strips_common_edge, rm_viewfactor_strips_common_edge, rm_viewfactor_strips_common_edge_f32, strips_2d,
            [w1, w2, angle], [1.0, 1.0, core_v::Float::atan2(1.0, 0.0)], [2.0, 3.0, 1.0], 4.0, 769;
        parallel_strips_offset, rm_viewfactor_parallel_strips_offset, rm_viewfactor_parallel_strips_offset_f32, strips_2d,
            [w1, w2, s, h], [1.0, 1.0, 0.0, 1.0], [2.0, 3.0, -1.0, 4.0], -1.0, 1025;
        parallel_cylinders, rm_viewfactor_parallel_cylinders, rm_viewfactor_parallel_cylinders_f32, tubes_2d,
            [r, d], [1.0, 2.0], [2.0, 5.0], -1.0, 513;
        concentric_cylinders, rm_viewfactor_concentric_cylinders, rm_viewfactor_concentric_cylinders_f32, tubes_2d,
            [r_inner, r_outer], [1.0, 2.0], [2.0, 5.0], -1.0, 513;
        plane_to_tube_row, rm_viewfactor_plane_to_tube_row, rm_viewfactor_plane_to_tube_row_f32, tubes_2d,
            [d, s], [1.0, 1.0], [2.0, 5.0], -1.0, 513;
        strip_to_cylinder, rm_viewfactor_strip_to_cylinder, rm_viewfactor_strip_to_cylinder_f32, tubes_2d,
            [r, b1, b2, c], [1.0, 0.0, 1.0, 2.0], [2.0, -1.0, 3.0, 4.0], -1.0, 1025;
        element_to_parallel_rectangle, rm_viewfactor_element_to_parallel_rectangle, rm_viewfactor_element_to_parallel_rectangle_f32, element_views,
            [a, b, c], [1.0, 1.0, 1.0], [2.0, 3.0, 4.0], -1.0, 769;
        element_to_perpendicular_rectangle, rm_viewfactor_element_to_perpendicular_rectangle, rm_viewfactor_element_to_perpendicular_rectangle_f32, element_views,
            [a, b, c], [1.0, 1.0, 1.0], [2.0, 3.0, 4.0], -1.0, 769;
        element_to_coaxial_disk, rm_viewfactor_element_to_coaxial_disk, rm_viewfactor_element_to_coaxial_disk_f32, element_views,
            [r, h], [1.0, 1.0], [2.0, 3.0], -1.0, 513;
        element_to_sphere, rm_viewfactor_element_to_sphere, rm_viewfactor_element_to_sphere_f32, element_views,
            [r, d], [1.0, 2.0], [2.0, 5.0], -1.0, 513;
    }
    #[rustfmt::skip]
    remaining_cases!(@special remaining_details_f64, f64, rm_viewfactor_concentric_spheres, rm_viewfactor_crossed_strings, rm_viewfactor_parallel_strips);
    #[rustfmt::skip]
    remaining_cases!(@special remaining_details_f32, f32, rm_viewfactor_concentric_spheres_f32, rm_viewfactor_crossed_strings_f32, rm_viewfactor_parallel_strips_f32);
    fn dirty_detail() -> RmViewfactorErrorDetail {
        RmViewfactorErrorDetail {
            code: -1,
            set: u32::MAX,
            expected: 9,
            found: 9,
            index: 9,
            expected_value: 9.0,
            found_value: 9.0,
            field: [1; 32],
            reason: [1; 128],
        }
    }
    fn assert_detail(d: &RmViewfactorErrorDetail, code: i32, field: &str, reason: &str) {
        assert_eq!(d.code, code);
        assert_eq!((d.set, d.expected, d.found, d.index), (0, 0, 0, 0));
        assert_eq!(d.expected_value.to_bits(), 0);
        assert_eq!(d.found_value.to_bits(), 0);
        for (buffer, text) in [(d.field.as_slice(), field), (d.reason.as_slice(), reason)] {
            for (byte, expected) in buffer.iter().zip(text.bytes().chain(core::iter::repeat(0))) {
                assert_eq!(u8::from_ne_bytes(byte.to_ne_bytes()), expected);
            }
        }
    }
    #[test]
    fn detail_layout_and_mapping() {
        assert_eq!(size_of::<RmViewfactorErrorDetail>(), 208);
        macro_rules! offset {
            ($($field:ident: $offset:expr),+) => {$(
                assert_eq!(core::mem::offset_of!(RmViewfactorErrorDetail, $field), $offset);
            )+};
        }
        offset!(code: 0, set: 4, expected: 8, found: 16, index: 24,
            expected_value: 32, found_value: 40, field: 48, reason: 80);
        assert_eq!(
            [
                RM_VIEWFACTOR_DETAIL_EXPECTED,
                RM_VIEWFACTOR_DETAIL_FOUND,
                RM_VIEWFACTOR_DETAIL_INDEX,
                RM_VIEWFACTOR_DETAIL_EXPECTED_VALUE,
                RM_VIEWFACTOR_DETAIL_FOUND_VALUE
            ],
            [1, 2, 4, 8, 16]
        );
        let error = Error::InvalidInput {
            name: "known",
            reason: "r",
        };
        assert_detail(
            &fault_of(&error, &["known", "known_len", "out"]).detail(),
            257,
            "known",
            "r",
        );
        assert_detail(
            &fault_of(&Error::NoValue { reason: "r" }, &[]).detail(),
            2,
            "",
            "r",
        );
    }
    #[test]
    fn text_boundaries() {
        for (text, expected) in [
            (
                "1234567890123456789012345678901",
                "1234567890123456789012345678901",
            ),
            (
                "12345678901234567890123456789012",
                "1234567890123456789012345678901",
            ),
            (
                "1234567890123456789012345678901234567890",
                "1234567890123456789012345678901",
            ),
            (
                "123456789012345678901234567890é",
                "123456789012345678901234567890",
            ),
        ] {
            let detail = Fault {
                code: 1,
                field: text,
                reason: text,
            }
            .detail();
            assert_detail(&detail, 1, expected, text);
            let bytes = detail.field.map(|b| u8::from_ne_bytes(b.to_ne_bytes()));
            assert_eq!(
                CStr::from_bytes_until_nul(&bytes).map(CStr::to_str),
                Ok(Ok(expected))
            );
        }
    }
    #[cfg(feature = "std")]
    #[test]
    fn reason_boundaries() {
        for (text, expected_len) in [
            ("a".repeat(127), 127),
            ("a".repeat(128), 127),
            ("a".repeat(140), 127),
            ("a".repeat(126) + "é", 126),
        ] {
            let mut buffer = [0; 128];
            copy_text(&text, &mut buffer);
            let bytes = buffer.map(|byte| u8::from_ne_bytes(byte.to_ne_bytes()));
            let text = CStr::from_bytes_until_nul(&bytes);
            assert_eq!(text.map(|s| s.to_bytes().len()), Ok(expected_len));
            assert!(text.is_ok_and(|s| s.to_str().is_ok()));
            assert!(bytes.iter().skip(expected_len).all(|byte| *byte == 0));
        }
    }
    #[cfg(feature = "std")]
    #[test]
    fn panic_detail() {
        let mut out = -7.0_f64;
        let mut detail = dirty_detail();
        let result = run(&raw mut out, 0, &[], || {
            std::panic::resume_unwind(Box::new(()))
        });
        assert_eq!(finish(result, &raw mut detail), 4);
        assert_detail(&detail, 4, "", "the library had an internal error");
        assert_eq!(out.to_bits(), (-7.0_f64).to_bits());
    }
    #[test]
    fn metadata_and_layout() {
        assert_eq!(error_code(&Error::NoValue { reason: "r" }, &["a"]), 2);
        let error = Error::InvalidInput {
            name: "b",
            reason: "r",
        };
        assert_eq!(error_code(&error, &["a", "b"]), 513);
        assert_eq!(error_code(&error, &["a"]), 1);
        assert_eq!(null_code(usize::MAX), RM_VIEWFACTOR_NULL_POINTER);
        assert_eq!(rm_viewfactor_error_kind(769), 1);
        for (code, name) in [
            (0, c"ok"),
            (1, c"invalid_input"),
            (2, c"no_value"),
            (3, c"null_pointer"),
            (4, c"panic"),
            (5, c"unknown_error"),
            (99, c"unknown"),
            (769, c"invalid_input"),
        ] {
            // SAFETY: The function returns a static NUL-terminated string.
            let actual = unsafe { CStr::from_ptr(rm_viewfactor_error_kind_name(code)) };
            assert_eq!(actual, name);
        }
        // SAFETY: The version export returns a static NUL-terminated string.
        let version = unsafe { CStr::from_ptr(rm_viewfactor_version()) };
        assert_eq!(version.to_bytes(), core_v::VERSION.as_bytes());
        macro_rules! layout {
            ($t:ty, $size:expr, $step:expr) => {
                assert_eq!(core::mem::size_of::<RmViewfactorRect<$t>>(), $size);
                assert_eq!(core::mem::offset_of!(RmViewfactorRect<$t>, x0), 0);
                assert_eq!(core::mem::offset_of!(RmViewfactorRect<$t>, x1), $step);
                assert_eq!(core::mem::offset_of!(RmViewfactorRect<$t>, y0), 2 * $step);
                assert_eq!(core::mem::offset_of!(RmViewfactorRect<$t>, y1), 3 * $step);
            };
        }
        layout!(f64, 32, 8);
        layout!(f32, 16, 4);
    }
}
