//! AVX2 kernels (4 lanes of `f64`, 8 lanes of `f32`). Each lane does the operations of the scalar
//! code in the same order: no fused multiply-add, no reordered sum. A lane with an invalid input
//! or a result that is not finite runs the scalar function, so errors are the scalar errors.
use crate::error::Error;
use crate::float::Float;
use core::arch::x86_64 as arch;
macro_rules! kernels {
    ($mod:ident, $t:ty, $l:expr, $w:expr, $vt:ident, $ld:ident, $st:ident, $set1:ident,
     $add:ident, $sub:ident, $mul:ident, $div:ident, $and:ident, $cmp:ident, $mask:ident) => {
        mod $mod {
            use super::{Error, Float, arch};
            type V = arch::$vt;
            const GT: i32 = arch::_CMP_GT_OQ;
            const LT: i32 = arch::_CMP_LT_OQ;
            const LE: i32 = arch::_CMP_LE_OQ;
            static ZERO: [$t; $l] = [0.0; $l];
            type Cols<'a, const N: usize> = [&'a [$t; $l]; N];
            #[target_feature(enable = "avx2")]
            fn ld(a: &[$t; $l]) -> V {
                // SAFETY: `a` is a reference to an array of the lane count; the load is unaligned.
                unsafe { arch::$ld(a.as_ptr()) }
            }
            #[target_feature(enable = "avx2")]
            fn st(v: V) -> [$t; $l] {
                let mut o = [<$t>::default(); $l];
                // SAFETY: `o` holds the lane count of elements; the store is unaligned.
                unsafe { arch::$st(o.as_mut_ptr(), v) };
                o
            }
            #[target_feature(enable = "avx2")]
            fn k(x: $t) -> V {
                arch::$set1(x)
            }
            #[target_feature(enable = "avx2")]
            fn cmp<const P: i32>(x: V, y: V) -> V {
                arch::$cmp::<P>(x, y)
            }
            #[target_feature(enable = "avx2")]
            fn pos(x: V) -> V {
                arch::$and(cmp::<GT>(x, k(0.0)), cmp::<LT>(x, k(<$t>::INFINITY)))
            }
            #[target_feature(enable = "avx2")]
            fn unit(x: V) -> V {
                arch::$and(pos(x), cmp::<LE>(x, k(1.0)))
            }
            #[target_feature(enable = "avx2")]
            fn exchange(c: &Cols<'_, 5>) -> ([$t; $l], i32) {
                let [e1, e2, a1, a2, f] = c;
                let (e1, e2, a1, a2, f) = (ld(e1), ld(e2), ld(a1), ld(a2), ld(f));
                let one = k(1.0);
                let ratio = arch::$div(a1, a2);
                let left = arch::$div(arch::$sub(one, e1), e1);
                let right = arch::$mul(arch::$div(arch::$sub(one, e2), e2), ratio);
                let sum = arch::$add(arch::$add(left, arch::$div(one, f)), right);
                let r = arch::$div(one, sum);
                let inputs = arch::$and(
                    arch::$and(unit(e1), unit(e2)),
                    arch::$and(unit(f), arch::$and(pos(a1), pos(a2))),
                );
                let inf = k(<$t>::INFINITY);
                let ok = arch::$and(
                    arch::$and(inputs, cmp::<LT>(ratio, inf)),
                    arch::$and(cmp::<LE>(arch::$mul(f, ratio), one), cmp::<LT>(r, inf)),
                );
                (st(r), arch::$mask(ok))
            }
            /// Same float type as `T` (the dispatcher checked the sizes): copy the bits across.
            #[inline(always)]
            fn back<T: Float>(x: $t) -> T {
                debug_assert_eq!(size_of::<T>(), size_of::<$t>());
                // SAFETY: `T` and `$t` are the same float type (equal size, checked by `views`).
                unsafe { core::ptr::read((&raw const x).cast::<T>()) }
            }
            macro_rules! driver {
                ($name:ident, $n:expr, $kernel:ident) => {
                    #[target_feature(enable = "avx2")]
                    pub(super) fn $name<T: Float>(
                        inp: [&[$t]; $n],
                        out: &mut [Result<T, Error>],
                        f: impl Fn([T; $n]) -> Result<T, Error>,
                    ) {
                        let len = out.len();
                        let mut lo = 0_usize;
                        while lo < len {
                            let hi = (lo + $l).min(len);
                            let (v, m) = if hi - lo == $l {
                                let mut cols: [&[$t; $l]; $n] = [&ZERO; $n];
                                for (c, s) in cols.iter_mut().zip(&inp) {
                                    *c = s
                                        .get(lo..hi)
                                        .and_then(|g| g.try_into().ok())
                                        .unwrap_or(&ZERO);
                                }
                                $kernel(&cols)
                            } else {
                                ([<$t>::default(); $l], 0)
                            };
                            let group = out.get_mut(lo..hi).unwrap_or_default();
                            for (i, (o, x)) in group.iter_mut().zip(v).enumerate() {
                                *o =
                                    if (m >> i) & 1 == 1 {
                                        Ok(back::<T>(x))
                                    } else {
                                        f(inp.map(|s| {
                                            s.get(lo + i).map_or(T::ZERO, |y| back::<T>(*y))
                                        }))
                                    };
                            }
                            lo = hi;
                        }
                    }
                };
            }
            driver!(run5, 5, exchange);
        }
    };
}
kernels!(
    k64,
    f64,
    4,
    core::convert::identity,
    __m256d,
    _mm256_loadu_pd,
    _mm256_storeu_pd,
    _mm256_set1_pd,
    _mm256_add_pd,
    _mm256_sub_pd,
    _mm256_mul_pd,
    _mm256_div_pd,
    _mm256_and_pd,
    _mm256_cmp_pd,
    _mm256_movemask_pd
);
kernels!(
    k32,
    f32,
    8,
    f64::from,
    __m256,
    _mm256_loadu_ps,
    _mm256_storeu_ps,
    _mm256_set1_ps,
    _mm256_add_ps,
    _mm256_sub_ps,
    _mm256_mul_ps,
    _mm256_div_ps,
    _mm256_and_ps,
    _mm256_cmp_ps,
    _mm256_movemask_ps
);
fn views<T: Float, U, const N: usize>(inp: [&[T]; N]) -> Option<[&[U]; N]> {
    if size_of::<T>() != size_of::<U>() {
        return None;
    }
    // SAFETY: `T` and `U` are the same float type (same size and alignment); the length is kept.
    Some(inp.map(|s| unsafe { core::slice::from_raw_parts(s.as_ptr().cast::<U>(), s.len()) }))
}
macro_rules! dispatch {
    ($inp:expr, $out:expr, $f:expr, $run:ident) => {
        if let Some(v) = views::<T, f64, _>($inp) {
            // SAFETY: the caller checked that the processor has AVX2 (`active`).
            unsafe { k64::$run(v, $out, $f) };
            true
        } else if let Some(v) = views::<T, f32, _>($inp) {
            // SAFETY: the caller checked that the processor has AVX2 (`active`).
            unsafe { k32::$run(v, $out, $f) };
            true
        } else {
            false
        }
    };
}
/// No AVX2 kernel of `concentric_spheres`: measured slower than the scalar kernel (one divide and
/// one multiply per element; the `Result` write costs more). Always false: use the scalar kernel.
pub(crate) fn lanes2<T: Float>(
    _a: &[T],
    _b: &[T],
    _out: &mut [Result<T, Error>],
    _f: fn(T, T) -> Result<T, Error>,
) -> bool {
    false
}
/// No AVX2 kernel of `reciprocity`: measured slower than the scalar kernel. Always false.
pub(crate) fn lanes3<T: Float>(
    _inp: [&[T]; 3],
    _out: &mut [Result<T, Error>],
    _f: fn(T, T, T) -> Result<T, Error>,
) -> bool {
    false
}
/// AVX2 kernel of `two_surface_exchange`; false when the SIMD kernel is not in use.
pub(crate) fn lanes5<T: Float>(
    inp: [&[T]; 5],
    out: &mut [Result<T, Error>],
    f: fn(T, T, T, T, T) -> Result<T, Error>,
) -> bool {
    super::active() && dispatch!(inp, out, |[a, b, c, d, e]| f(a, b, c, d, e), run5)
}
