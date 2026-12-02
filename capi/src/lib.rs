//! Stateless C interface. Outputs are written only on code 0; returned strings are static.
#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::c_char;
use ricemath_viewfactor::{Error, Rect};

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
        Error::InvalidInput { name, .. } => inputs
            .iter()
            .position(|input| input == name)
            .map_or(RM_VIEWFACTOR_INVALID_INPUT, |k| {
                position_code(RM_VIEWFACTOR_INVALID_INPUT, k)
            }),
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
    out_pos: usize,
    inputs: &[&str],
    f: impl FnOnce() -> Result<V, Error>,
) -> i32 {
    if out.is_null() {
        return null_code(out_pos);
    }
    #[cfg(feature = "std")]
    let Ok(result) = std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)) else {
        return RM_VIEWFACTOR_PANIC;
    };
    #[cfg(not(feature = "std"))]
    let result = f();
    match result {
        Ok(v) => {
            // SAFETY: out was checked non-null and the caller guarantees one valid aligned write.
            unsafe {
                out.write(v);
            }
            RM_VIEWFACTOR_OK
        }
        Err(e) => error_code(&e, inputs),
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
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: $t,)+ out: *mut $t) -> i32 {
            let inputs = &[$(stringify!($arg)),+];
            run(out, inputs.len(), inputs, || $core($($arg),+))
        }
    };
}
#[rustfmt::skip]
vf!("Reverse view factor by reciprocity.", rm_viewfactor_reciprocity, rm_viewfactor_reciprocity_f32, ricemath_viewfactor::relations::reciprocity, f12, a1, a2);
#[rustfmt::skip]
vf!("View factor of equal opposed parallel rectangles.", rm_viewfactor_parallel_rectangles, rm_viewfactor_parallel_rectangles_f32, ricemath_viewfactor::rectangle_pairs::parallel_rectangles, a, b, c);
#[rustfmt::skip]
vf!("View factor of perpendicular rectangles with a common edge.", rm_viewfactor_perpendicular_rectangles, rm_viewfactor_perpendicular_rectangles_f32, ricemath_viewfactor::rectangle_pairs::perpendicular_rectangles, w, h, l);

/// View factor of parallel rectangles with an offset.
/// # Safety
/// Non-null `r1` and `r2` must be valid and aligned for one read each.
/// `out` must be null or valid and aligned for one write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_viewfactor_parallel_rectangles_offset(
    r1: *const RmViewfactorRect<f64>,
    r2: *const RmViewfactorRect<f64>,
    z: f64,
    out: *mut f64,
) -> i32 {
    if r1.is_null() {
        return null_code(0);
    }
    if r2.is_null() {
        return null_code(1);
    }
    run(out, 3, &["r1", "r2", "z", "out"], || {
        // SAFETY: r1 is non-null and the caller guarantees a valid aligned read.
        let a = unsafe { r1.read() };
        // SAFETY: r2 is non-null and the caller guarantees a valid aligned read.
        let b = unsafe { r2.read() };
        ricemath_viewfactor::parallel_rectangles_offset(rect_of(&a), rect_of(&b), z)
    })
}
/// Last view factor by the summation rule.
/// # Safety
/// Non-null `known` must be aligned and readable for `known_len` contiguous elements
/// in one allocation, totaling at most `isize::MAX` bytes, even for zero length.
/// `out` must be null or valid and aligned for one write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_viewfactor_summation_remainder(
    known: *const f64,
    known_len: usize,
    out: *mut f64,
) -> i32 {
    if known.is_null() {
        return null_code(0);
    }
    run(out, 2, &["known", "known_len", "out"], || {
        // SAFETY: known is non-null; the caller guarantees alignment, extent and validity.
        let values = unsafe { core::slice::from_raw_parts(known, known_len) };
        ricemath_viewfactor::summation_remainder(values)
    })
}
/// View factor of parallel rectangles with an offset.
/// # Safety
/// Non-null `r1` and `r2` must be valid and aligned for one read each.
/// `out` must be null or valid and aligned for one write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_viewfactor_parallel_rectangles_offset_f32(
    r1: *const RmViewfactorRect<f32>,
    r2: *const RmViewfactorRect<f32>,
    z: f32,
    out: *mut f32,
) -> i32 {
    if r1.is_null() {
        return null_code(0);
    }
    if r2.is_null() {
        return null_code(1);
    }
    run(out, 3, &["r1", "r2", "z", "out"], || {
        // SAFETY: r1 is non-null and the caller guarantees a valid aligned read.
        let a = unsafe { r1.read() };
        // SAFETY: r2 is non-null and the caller guarantees a valid aligned read.
        let b = unsafe { r2.read() };
        ricemath_viewfactor::parallel_rectangles_offset(rect_of(&a), rect_of(&b), z)
    })
}
/// Last view factor by the summation rule.
/// # Safety
/// Non-null `known` must be aligned and readable for `known_len` contiguous elements
/// in one allocation, totaling at most `isize::MAX` bytes, even for zero length.
/// `out` must be null or valid and aligned for one write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_viewfactor_summation_remainder_f32(
    known: *const f32,
    known_len: usize,
    out: *mut f32,
) -> i32 {
    if known.is_null() {
        return null_code(0);
    }
    run(out, 2, &["known", "known_len", "out"], || {
        // SAFETY: known is non-null; the caller guarantees alignment, extent and validity.
        let values = unsafe { core::slice::from_raw_parts(known, known_len) };
        ricemath_viewfactor::summation_remainder(values)
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use core::ffi::CStr;
    use ricemath_viewfactor as core_v;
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
                    check!(
                        $rec(0.25, 1.0, 2.0, &raw mut out),
                        core_v::reciprocity(0.25, 1.0, 2.0)
                    );
                    check!(
                        $par(1.0, 1.0, 1.0, &raw mut out),
                        core_v::parallel_rectangles(1.0, 1.0, 1.0)
                    );
                    check!(
                        $per(1.0, 2.0, 0.5, &raw mut out),
                        core_v::perpendicular_rectangles(1.0, 2.0, 0.5)
                    );
                    let r = rectangle(0.0, 1.0, 0.0, 1.0);
                    let a = rectangle(0.0, 2.0, 0.0, 3.0);
                    let b = rectangle(1.0, 4.0, 2.0, 6.0);
                    for (r1, r2, z) in [(r, r, 1.0), (a, b, 0.5)] {
                        let expected =
                            core_v::parallel_rectangles_offset(rect_of(&r1), rect_of(&r2), z);
                        check!(
                            $offset(&raw const r1, &raw const r2, z, &raw mut out),
                            expected
                        );
                    }
                    let known: [$t; 2] = [0.5, 0.25];
                    for len in [2, 0] {
                        check!(
                            $sum(known.as_ptr(), len, &raw mut out),
                            core_v::summation_remainder(&known[..len])
                        );
                    }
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
                    error!($par(-1.0, 1.0, 1.0, &raw mut out), 257);
                    error!($per(1.0, 2.0, <$t>::NAN, &raw mut out), 769);
                    error!($rec(0.1, 1_000_000.0, 1.0, &raw mut out), 2);
                    let excessive: [$t; 2] = [0.6, 0.5];
                    error!($sum(excessive.as_ptr(), 2, &raw mut out), 2);
                    let invalid: [$t; 1] = [1.5];
                    error!($sum(invalid.as_ptr(), 1, &raw mut out), 257);
                    let r = rectangle(0.0, 1.0, 0.0, 1.0);
                    let rp = &raw const r;
                    let bad = rectangle(0.0, 0.0, 0.0, 1.0);
                    error!($offset(rp, &raw const bad, 1.0, &raw mut out), 513);
                    error!($offset(rp, rp, <$t>::NAN, &raw mut out), 769);
                    error!($par(1.0, 1.0, 1.0, core::ptr::null_mut()), 1027);
                    error!($sum(core::ptr::null(), 0, &raw mut out), 259);
                    error!($sum(excessive.as_ptr(), 2, core::ptr::null_mut()), 771);
                    error!($offset(core::ptr::null(), rp, 1.0, &raw mut out), 259);
                    error!($offset(rp, core::ptr::null(), 1.0, &raw mut out), 515);
                    error!($offset(rp, rp, 1.0, core::ptr::null_mut()), 1027);
                }
            }
        };
    }
    #[rustfmt::skip]
    cases!(values_f64, f64, rm_viewfactor_reciprocity, rm_viewfactor_parallel_rectangles, rm_viewfactor_perpendicular_rectangles, rm_viewfactor_parallel_rectangles_offset, rm_viewfactor_summation_remainder);
    #[rustfmt::skip]
    cases!(values_f32, f32, rm_viewfactor_reciprocity_f32, rm_viewfactor_parallel_rectangles_f32, rm_viewfactor_perpendicular_rectangles_f32, rm_viewfactor_parallel_rectangles_offset_f32, rm_viewfactor_summation_remainder_f32);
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
