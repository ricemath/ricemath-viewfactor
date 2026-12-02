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
fn run<V>(out: *mut V, k: usize, inputs: &[&str], f: impl FnOnce() -> Result<V, Error>) -> i32 {
    if out.is_null() {
        return null_code(k);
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
                    check!($rec(0.25, 1.0, 2.0, &raw mut out), core_v::reciprocity(0.25, 1.0, 2.0));
                    check!($par(1.0, 1.0, 1.0, &raw mut out), core_v::parallel_rectangles(1.0, 1.0, 1.0));
                    check!($per(1.0, 2.0, 0.5, &raw mut out), core_v::perpendicular_rectangles(1.0, 2.0, 0.5));
                    let r = rectangle(0.0, 1.0, 0.0, 1.0);
                    let a = rectangle(0.0, 2.0, 0.0, 3.0);
                    let b = rectangle(1.0, 4.0, 2.0, 6.0);
                    for (r1, r2, z) in [(r, r, 1.0), (a, b, 0.5)] {
                        let expected =
                            core_v::parallel_rectangles_offset(rect_of(&r1), rect_of(&r2), z);
                        check!($offset(&raw const r1, &raw const r2, z, &raw mut out), expected);
                    }
                    let known: [$t; 2] = [0.5, 0.25];
                    for len in [2, 0] {
                        check!($sum(known.as_ptr(), len, &raw mut out), core_v::summation_remainder(&known[..len]));
                    }
                }
                #[test]
                fn error_details() {
                    let marker: $t = -7.0;
                    let mut out = marker;
                    let mut detail = dirty_detail();
                    macro_rules! check {
                        ($call:ident($($arg:expr),*), $code:expr, $field:expr, $reason:expr) => {{
                            detail = dirty_detail();
                            // SAFETY: All non-null pointers refer to separate aligned local storage.
                            let code = unsafe { $call($($arg,)* &raw mut detail) };
                            assert_eq!(code, $code);
                            assert_detail(&detail, $code, $field, $reason);
                            // SAFETY: Null detail is allowed; other pointers refer to local storage.
                            assert_eq!(unsafe { $call($($arg,)* core::ptr::null_mut()) }, code);
                            assert_eq!(out.to_bits(), marker.to_bits());
                        }};
                    }
                    check!($par(-1.0, 1.0, 1.0, &raw mut out), 257, "a", "must be at least 0");
                    let r = rectangle(0.0, 1.0, 0.0, 1.0);
                    let bad = rectangle(0.0, 0.0, 0.0, 1.0);
                    check!($offset(&raw const r, &raw const bad, 1.0, &raw mut out), 513, "r2", "x0 must be less than x1 and y0 less than y1");
                    check!($rec(0.1, 1_000_000.0, 1.0, &raw mut out), 2, "", "the reciprocity result is greater than 1");
                    check!($par(1.0, 1.0, 1.0, core::ptr::null_mut()), 1027, "out", "the pointer is null");
                    check!($offset(&raw const r, core::ptr::null(), 1.0, &raw mut out), 515, "r2", "the pointer is null");
                    check!($offset(core::ptr::null(), &raw const r, 1.0, &raw mut out), 259, "r1", "the pointer is null");
                    check!($sum(core::ptr::null(), 0, &raw mut out), 259, "known", "the pointer is null");
                    // SAFETY: Both output pointers refer to separate aligned local storage.
                    assert_eq!(unsafe { $par(1.0, 1.0, 1.0, &raw mut out, &raw mut detail) }, 0);
                    assert_detail(&detail, 0, "", "");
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
    fn dirty_detail() -> RmViewfactorErrorDetail {
        RmViewfactorErrorDetail {
            code: -1, set: u32::MAX, expected: 9, found: 9, index: 9,
            expected_value: 9.0, found_value: 9.0, field: [1; 32], reason: [1; 128],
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
        assert_eq!(core::mem::size_of::<RmViewfactorErrorDetail>(), 208);
        macro_rules! offset {
            ($($field:ident: $offset:expr),+) => {$(
                assert_eq!(core::mem::offset_of!(RmViewfactorErrorDetail, $field), $offset);
            )+};
        }
        offset!(code: 0, set: 4, expected: 8, found: 16, index: 24,
            expected_value: 32, found_value: 40, field: 48, reason: 80);
        assert_eq!([RM_VIEWFACTOR_DETAIL_EXPECTED, RM_VIEWFACTOR_DETAIL_FOUND,
            RM_VIEWFACTOR_DETAIL_INDEX, RM_VIEWFACTOR_DETAIL_EXPECTED_VALUE,
            RM_VIEWFACTOR_DETAIL_FOUND_VALUE], [1, 2, 4, 8, 16]);
        let error = Error::InvalidInput { name: "known", reason: "r" };
        assert_detail(&fault_of(&error, &["known", "known_len", "out"]).detail(), 257, "known", "r");
        assert_detail(&fault_of(&Error::NoValue { reason: "r" }, &[]).detail(), 2, "", "r");
    }
    #[test]
    fn text_boundaries() {
        for (text, expected) in [
            ("1234567890123456789012345678901", "1234567890123456789012345678901"),
            ("12345678901234567890123456789012", "1234567890123456789012345678901"),
            ("1234567890123456789012345678901234567890", "1234567890123456789012345678901"),
            ("123456789012345678901234567890é", "123456789012345678901234567890"),
        ] {
            let detail = Fault { code: 1, field: text, reason: text }.detail();
            assert_detail(&detail, 1, expected, text);
            let bytes = detail.field.map(|b| u8::from_ne_bytes(b.to_ne_bytes()));
            assert_eq!(CStr::from_bytes_until_nul(&bytes).map(CStr::to_str), Ok(Ok(expected)));
        }
    }
    #[cfg(feature = "std")]
    #[test]
    fn panic_detail() {
        let mut out = -7.0_f64;
        let mut detail = dirty_detail();
        let result = run(&raw mut out, 0, &[], || std::panic::resume_unwind(std::boxed::Box::new(())));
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
