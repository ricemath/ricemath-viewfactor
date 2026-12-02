#[cfg(test)]
mod tests {
    use super::*;
    use core::ffi::CStr;
    macro_rules! cases {
        ($test:ident, $t:ty, $rec:ident, $par:ident, $per:ident, $offset:ident, $sum:ident) => {
            #[test]
            fn $test() {
                let mut out: $t = -7.0;
                macro_rules! check {
                    ($call:expr, $expected:expr) => {{
                        // SAFETY: Every non-null pointer refers to live aligned local storage.
                        assert_eq!(unsafe { $call }, 0);
                        assert_eq!(Ok(out.to_bits()), $expected.map(<$t>::to_bits));
                    }};
                }
                check!($rec(0.25, 1.0, 2.0, &raw mut out), ricemath_viewfactor::reciprocity(0.25 as $t, 1.0, 2.0));
                check!($par(1.0, 1.0, 1.0, &raw mut out), ricemath_viewfactor::parallel_rectangles(1.0 as $t, 1.0, 1.0));
                check!($per(1.0, 2.0, 0.5, &raw mut out), ricemath_viewfactor::perpendicular_rectangles(1.0 as $t, 2.0, 0.5));
                let r = RmViewfactorRect { x0: 0.0 as $t, x1: 1.0, y0: 0.0, y1: 1.0 };
                let a = RmViewfactorRect { x1: 2.0, y1: 3.0, ..r };
                let b = RmViewfactorRect { x0: 1.0, x1: 4.0, y0: 2.0, y1: 6.0 };
                for (r1, r2, z) in [(r, r, 1.0), (a, b, 0.5)] {
                    check!($offset(&raw const r1, &raw const r2, z, &raw mut out), ricemath_viewfactor::parallel_rectangles_offset(rect_of(&r1), rect_of(&r2), z));
                }
                let known: [$t; 2] = [0.5, 0.25];
                for len in [2, 0] {
                    check!($sum(known.as_ptr(), len, &raw mut out), ricemath_viewfactor::summation_remainder(&known[..len]));
                }
                macro_rules! error {
                    ($call:expr, $code:expr) => {{
                        out = -7.0;
                        // SAFETY: Null pointers are allowed; other pointers refer to live local storage.
                        assert_eq!(unsafe { $call }, $code);
                        assert_eq!(out.to_bits(), (-7.0 as $t).to_bits());
                    }};
                }
                error!($par(-1.0, 1.0, 1.0, &raw mut out), 257);
                error!($per(1.0, 2.0, <$t>::NAN, &raw mut out), 769);
                error!($rec(0.1, 1_000_000.0, 1.0, &raw mut out), 2);
                let excessive: [$t; 2] = [0.6, 0.5];
                error!($sum(excessive.as_ptr(), 2, &raw mut out), 2);
                let invalid: [$t; 1] = [1.5];
                error!($sum(invalid.as_ptr(), 1, &raw mut out), 257);
                let bad = RmViewfactorRect { x1: r.x0, ..r };
                error!($offset(&raw const r, &raw const bad, 1.0, &raw mut out), 513);
                error!($offset(&raw const r, &raw const r, <$t>::NAN, &raw mut out), 769);
                error!($par(1.0, 1.0, 1.0, core::ptr::null_mut()), 1027);
                error!($sum(core::ptr::null(), 0, &raw mut out), 259);
                error!($sum(known.as_ptr(), 2, core::ptr::null_mut()), 771);
                error!($offset(core::ptr::null(), &raw const r, 1.0, &raw mut out), 259);
                error!($offset(&raw const r, core::ptr::null(), 1.0, &raw mut out), 515);
                error!($offset(&raw const r, &raw const r, 1.0, core::ptr::null_mut()), 1027);
            }
        };
    }
    cases!(values_f64, f64, rm_viewfactor_reciprocity, rm_viewfactor_parallel_rectangles, rm_viewfactor_perpendicular_rectangles, rm_viewfactor_parallel_rectangles_offset, rm_viewfactor_summation_remainder);
    cases!(values_f32, f32, rm_viewfactor_reciprocity_f32, rm_viewfactor_parallel_rectangles_f32, rm_viewfactor_perpendicular_rectangles_f32, rm_viewfactor_parallel_rectangles_offset_f32, rm_viewfactor_summation_remainder_f32);
    #[test]
    fn metadata_and_layout() {
        assert_eq!(error_code(&Error::NoValue { reason: "r" }, &["a"]), 2);
        let error = Error::InvalidInput { name: "b", reason: "r" };
        assert_eq!(error_code(&error, &["a", "b"]), 513);
        assert_eq!(error_code(&error, &["a"]), 1);
        assert_eq!(null_code(usize::MAX), RM_VIEWFACTOR_NULL_POINTER);
        assert_eq!(rm_viewfactor_error_kind(769), 1);
        for (code, name) in [(0, c"ok"), (1, c"invalid_input"), (2, c"no_value"), (3, c"null_pointer"), (4, c"panic"), (5, c"unknown_error"), (99, c"unknown"), (769, c"invalid_input")] {
            // SAFETY: The function returns a static NUL-terminated string.
            assert_eq!(unsafe { CStr::from_ptr(rm_viewfactor_error_kind_name(code)) }, name);
        }
        // SAFETY: The version export returns a static NUL-terminated string.
        assert_eq!(unsafe { CStr::from_ptr(rm_viewfactor_version()) }.to_bytes(), ricemath_viewfactor::VERSION.as_bytes());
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
