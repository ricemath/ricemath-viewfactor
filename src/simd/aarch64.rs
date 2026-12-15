//! NEON kernels (2 lanes of `f64`, 4 lanes of `f32`). Each lane does the operations of the scalar
//! code in the same order: separate multiply and add, no fused multiply-add, no reordered sum. A
//! lane with an invalid input or a result that is not finite runs the scalar function.
use crate::error::Error;
use crate::float::Float;
use core::arch::aarch64 as arch;
macro_rules! kernels {
    ($mod:ident, $t:ty, $l:expr, $w:expr, $vt:ident, $mt:ident, $ld:ident, $sv:ident, $set1:ident,
     $add:ident, $sub:ident, $mul:ident, $div:ident, $and:ident, $gt:ident, $lt:ident,
     $le:ident, $mst:ident, $mz:expr) => {
        mod $mod {
            use super::{Error, Float, arch};
            type V = arch::$vt;
            type M = arch::$mt;
            type Cols<const N: usize> = [[$t; $l]; N];
            #[target_feature(enable = "neon")]
            fn ld(a: &[$t; $l]) -> V {
                // SAFETY: `a` is a reference to an array of the lane count.
                unsafe { arch::$ld(a.as_ptr()) }
            }
            #[target_feature(enable = "neon")]
            fn st(v: V) -> [$t; $l] {
                let mut o = [<$t>::default(); $l];
                // SAFETY: `o` holds the lane count of elements.
                unsafe { arch::$sv(o.as_mut_ptr(), v) };
                o
            }
            #[target_feature(enable = "neon")]
            fn bits(m: M) -> u32 {
                let mut o = [$mz; $l];
                // SAFETY: `o` holds the lane count of elements.
                unsafe { arch::$mst(o.as_mut_ptr(), m) };
                o.iter()
                    .enumerate()
                    .fold(0, |s, (i, x)| s | (u32::from(*x != 0) << i))
            }
            #[target_feature(enable = "neon")]
            fn k(x: $t) -> V {
                arch::$set1(x)
            }
            #[target_feature(enable = "neon")]
            fn pos(x: V) -> M {
                arch::$and(arch::$gt(x, k(0.0)), arch::$lt(x, k(<$t>::INFINITY)))
            }
            #[target_feature(enable = "neon")]
            fn unit(x: V) -> M {
                arch::$and(pos(x), arch::$le(x, k(1.0)))
            }
            #[target_feature(enable = "neon")]
            fn spheres(c: &Cols<2>) -> ([$t; $l], u32) {
                let [a, b] = c;
                let (ri, ro) = (ld(a), ld(b));
                let t = arch::$div(ri, ro);
                let r = arch::$mul(t, t);
                let ok = arch::$and(
                    arch::$and(pos(ri), pos(ro)),
                    arch::$and(arch::$gt(ro, ri), arch::$lt(r, k(<$t>::INFINITY))),
                );
                (st(r), bits(ok))
            }
            #[target_feature(enable = "neon")]
            fn reciprocity(c: &Cols<3>) -> ([$t; $l], u32) {
                let [f, a1, a2] = c;
                let (f, a1, a2) = (ld(f), ld(a1), ld(a2));
                let r = arch::$mul(f, arch::$div(a1, a2));
                let ok = arch::$and(
                    arch::$and(unit(f), arch::$and(pos(a1), pos(a2))),
                    arch::$le(r, k(1.0)),
                );
                (st(r), bits(ok))
            }
            #[target_feature(enable = "neon")]
            fn exchange(c: &Cols<5>) -> ([$t; $l], u32) {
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
                    arch::$and(inputs, arch::$lt(ratio, inf)),
                    arch::$and(arch::$le(arch::$mul(f, ratio), one), arch::$lt(r, inf)),
                );
                (st(r), bits(ok))
            }
            macro_rules! driver {
                ($name:ident, $n:expr, $kernel:ident) => {
                    #[target_feature(enable = "neon")]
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
    2,
    core::convert::identity,
    float64x2_t,
    uint64x2_t,
    vld1q_f64,
    vst1q_f64,
    vdupq_n_f64,
    vaddq_f64,
    vsubq_f64,
    vmulq_f64,
    vdivq_f64,
    vandq_u64,
    vcgtq_f64,
    vcltq_f64,
    vcleq_f64,
    vst1q_u64,
    0_u64
);
kernels!(
    k32,
    f32,
    4,
    f64::from,
    float32x4_t,
    uint32x4_t,
    vld1q_f32,
    vst1q_f32,
    vdupq_n_f32,
    vaddq_f32,
    vsubq_f32,
    vmulq_f32,
    vdivq_f32,
    vandq_u32,
    vcgtq_f32,
    vcltq_f32,
    vcleq_f32,
    vst1q_u32,
    0_u32
);
fn views<T: Float, U, const N: usize>(inp: [&[T]; N]) -> Option<[&[U]; N]> {
    if size_of::<T>() != size_of::<U>() {
        return None;
    }
    // SAFETY: `T` and `U` are the same float type (same size and alignment); the length is kept.
    Some(inp.map(|s| unsafe { core::slice::from_raw_parts(s.as_ptr().cast::<U>(), s.len()) }))
}
macro_rules! lanes {
    ($name:ident, $n:expr, $run:ident, $doc:expr, ($($a:ident),+), $fty:ty) => {
        #[doc = $doc]
        pub(crate) fn $name<T: Float>(
            inp: [&[T]; $n],
            out: &mut [Result<T, Error>],
            f: $fty,
        ) -> bool {
            if !super::active() {
                return false;
            }
            if let Some(v) = views::<T, f64, _>(inp) {
                // SAFETY: NEON is part of every ARM64 processor.
                unsafe { k64::$run(v, out, |[$($a),+]| f($($a),+)) };
                true
            } else if let Some(v) = views::<T, f32, _>(inp) {
                // SAFETY: NEON is part of every ARM64 processor.
                unsafe { k32::$run(v, out, |[$($a),+]| f($($a),+)) };
                true
            } else {
                false
            }
        }
    };
}
lanes!(
    lanes2,
    2,
    run2,
    "NEON kernel of `concentric_spheres`; false when not in use.",
    (x, y),
    fn(T, T) -> Result<T, Error>
);
lanes!(
    lanes3,
    3,
    run3,
    "NEON kernel of `reciprocity`; false when not in use.",
    (x, y, z),
    fn(T, T, T) -> Result<T, Error>
);
lanes!(
    lanes5,
    5,
    run5,
    "NEON kernel of `two_surface_exchange`; false when not in use.",
    (a, b, c, d, e),
    fn(T, T, T, T, T) -> Result<T, Error>
);
