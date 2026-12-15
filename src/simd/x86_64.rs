//! AVX2 kernels (4 lanes of `f64`, 8 lanes of `f32`). Each lane does the operations of the scalar
//! code in the same order: no fused multiply-add, no reordered sum. A lane with an invalid input
//! or a result that is not finite runs the scalar function, so errors are the scalar errors.

use core::arch::x86_64 as arch;

use crate::error::Error;
use crate::float::Float;

/// Defines the lane kernels and the chunk drivers of one float type.
macro_rules! kernels {
    ($mod:ident, $t:ty, $l:expr, $w:expr, $vt:ident, $ld:ident, $st:ident, $set1:ident,
     $add:ident, $sub:ident, $mul:ident, $div:ident, $and:ident, $cmp:ident, $mask:ident) => {
        mod $mod {
            use super::{Error, Float, arch};

            type V = arch::$vt;
            type Cols<const N: usize> = [[$t; $l]; N];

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
            fn gt(x: V, y: V) -> V {
                arch::$cmp::<{ arch::_CMP_GT_OQ }>(x, y)
            }

            #[target_feature(enable = "avx2")]
            fn lt(x: V, y: V) -> V {
                arch::$cmp::<{ arch::_CMP_LT_OQ }>(x, y)
            }

            #[target_feature(enable = "avx2")]
            fn le(x: V, y: V) -> V {
                arch::$cmp::<{ arch::_CMP_LE_OQ }>(x, y)
            }

            /// Finite and greater than 0 (false for NaN).
            #[target_feature(enable = "avx2")]
            fn pos(x: V) -> V {
                arch::$and(gt(x, k(0.0)), lt(x, k(<$t>::INFINITY)))
            }

            /// In `(0, 1]`.
            #[target_feature(enable = "avx2")]
            fn unit(x: V) -> V {
                arch::$and(pos(x), le(x, k(1.0)))
            }

            #[target_feature(enable = "avx2")]
            fn spheres(c: &Cols<2>) -> ([$t; $l], i32) {
                let [a, b] = c;
                let (ri, ro) = (ld(a), ld(b));
                let t = arch::$div(ri, ro);
                let r = arch::$mul(t, t);
                let ok = arch::$and(
                    arch::$and(pos(ri), pos(ro)),
                    arch::$and(gt(ro, ri), lt(r, k(<$t>::INFINITY))),
                );
                (st(r), arch::$mask(ok))
            }

            #[target_feature(enable = "avx2")]
            fn reciprocity(c: &Cols<3>) -> ([$t; $l], i32) {
                let [f, a1, a2] = c;
                let (f, a1, a2) = (ld(f), ld(a1), ld(a2));
                let r = arch::$mul(f, arch::$div(a1, a2));
                let ok = arch::$and(
                    arch::$and(unit(f), arch::$and(pos(a1), pos(a2))),
                    le(r, k(1.0)),
                );
                (st(r), arch::$mask(ok))
            }

            #[target_feature(enable = "avx2")]
            fn exchange(c: &Cols<5>) -> ([$t; $l], i32) {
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
                    arch::$and(inputs, lt(ratio, inf)),
                    arch::$and(le(arch::$mul(f, ratio), one), lt(r, inf)),
                );
                (st(r), arch::$mask(ok))
            }

            /// Runs the kernel on chunks of the lane count; the last short chunk runs `f`.
            macro_rules! driver {
                ($name:ident, $n:expr, $kernel:ident) => {
                    #[target_feature(enable = "avx2")]
                    pub(super) fn $name<T: Float>(
                        inp: [&[$t]; $n],
                        out: &mut [Result<T, Error>],
                        f: impl Fn([T; $n]) -> Result<T, Error>,
                    ) {
                        let mut base = 0_usize;
                        for chunk in out.chunks_mut($l) {
                            let lo = base;
                            base += chunk.len();
                            let mut cols: Cols<$n> = [[<$t>::default(); $l]; $n];
                            for (col, s) in cols.iter_mut().zip(inp) {
                                for (d, v) in col.iter_mut().zip(s.iter().skip(lo)) {
                                    *d = *v;
                                }
                            }
                            let (v, m) = if chunk.len() == $l {
                                $kernel(&cols)
                            } else {
                                ([<$t>::default(); $l], 0)
                            };
                            for (i, (o, x)) in chunk.iter_mut().zip(v).enumerate() {
                                *o = if (m >> i) & 1 == 1 {
                                    Ok(T::from_f64($w(x)))
                                } else {
                                    f(cols
                                        .map(|c| c.get(i).map_or(T::ZERO, |x| T::from_f64($w(*x)))))
                                };
                            }
                        }
                    }
                };
            }
            driver!(run2, 2, spheres);
            driver!(run3, 3, reciprocity);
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

/// Views the slices of `T` as slices of `U` when both have the same size (both `f32` or both
/// `f64`, because `Float` is sealed); `None` otherwise.
fn views<T: Float, U, const N: usize>(inp: [&[T]; N]) -> Option<[&[U]; N]> {
    if size_of::<T>() != size_of::<U>() {
        return None;
    }
    // SAFETY: `T` and `U` are the same float type (same size and alignment); the length is kept.
    Some(inp.map(|s| unsafe { core::slice::from_raw_parts(s.as_ptr().cast::<U>(), s.len()) }))
}

/// Calls the driver of the float type of `T`; returns false when `T` is neither.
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

/// AVX2 kernel of `concentric_spheres`; false when the SIMD kernel is not in use.
pub(crate) fn lanes2<T: Float>(
    a: &[T],
    b: &[T],
    out: &mut [Result<T, Error>],
    f: fn(T, T) -> Result<T, Error>,
) -> bool {
    super::active() && dispatch!([a, b], out, |[x, y]| f(x, y), run2)
}

/// AVX2 kernel of `reciprocity`; false when the SIMD kernel is not in use.
pub(crate) fn lanes3<T: Float>(
    inp: [&[T]; 3],
    out: &mut [Result<T, Error>],
    f: fn(T, T, T) -> Result<T, Error>,
) -> bool {
    super::active() && dispatch!(inp, out, |[x, y, z]| f(x, y, z), run3)
}

/// AVX2 kernel of `two_surface_exchange`; false when the SIMD kernel is not in use.
pub(crate) fn lanes5<T: Float>(
    inp: [&[T]; 5],
    out: &mut [Result<T, Error>],
    f: fn(T, T, T, T, T) -> Result<T, Error>,
) -> bool {
    super::active() && dispatch!(inp, out, |[a, b, c, d, e]| f(a, b, c, d, e), run5)
}
