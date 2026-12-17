//! Scalar lane kernels. Each lane calls the scalar function, so a batch result has the same
//! bits as the scalar result. The lanes are handled in chunks of at most [`CHUNK`].

use crate::error::Error;
use crate::float::Float;

/// The most lanes of one chunk.
pub(crate) const CHUNK: usize = 64;

/// The name of the kernel in use.
pub(crate) fn name() -> &'static str {
    #[cfg(feature = "simd")]
    return crate::simd::name();
    #[cfg(not(feature = "simd"))]
    "scalar"
}

/// Runs `f` on each lane of two input slices. The caller has checked the lengths.
pub(crate) fn lanes2<T: Float>(
    a: &[T],
    b: &[T],
    out: &mut [Result<T, Error>],
    f: fn(T, T) -> Result<T, Error>,
) {
    #[cfg(all(feature = "simd", target_arch = "x86_64"))]
    if crate::simd::x86_64::lanes2(a, b, out, f) {
        return;
    }
    #[cfg(all(feature = "simd", target_arch = "aarch64"))]
    if crate::simd::aarch64::lanes2([a, b], out, f) {
        return;
    }
    for ((ca, cb), co) in a
        .chunks(CHUNK)
        .zip(b.chunks(CHUNK))
        .zip(out.chunks_mut(CHUNK))
    {
        for ((x, y), o) in ca.iter().zip(cb).zip(co) {
            *o = f(*x, *y);
        }
    }
}

/// Runs `f` on each lane of three input slices. The caller has checked the lengths.
pub(crate) fn lanes3<T: Float>(
    a: &[T],
    b: &[T],
    c: &[T],
    out: &mut [Result<T, Error>],
    f: fn(T, T, T) -> Result<T, Error>,
) {
    #[cfg(all(feature = "simd", target_arch = "x86_64"))]
    if crate::simd::x86_64::lanes3([a, b, c], out, f) {
        return;
    }
    #[cfg(all(feature = "simd", target_arch = "aarch64"))]
    if crate::simd::aarch64::lanes3([a, b, c], out, f) {
        return;
    }
    for (((ca, cb), cc), co) in a
        .chunks(CHUNK)
        .zip(b.chunks(CHUNK))
        .zip(c.chunks(CHUNK))
        .zip(out.chunks_mut(CHUNK))
    {
        for (((x, y), z), o) in ca.iter().zip(cb).zip(cc).zip(co) {
            *o = f(*x, *y, *z);
        }
    }
}

/// Runs `f` on each lane of five input slices. The caller has checked the lengths.
pub(crate) fn lanes5<T: Float>(
    inputs: [&[T]; 5],
    out: &mut [Result<T, Error>],
    f: fn(T, T, T, T, T) -> Result<T, Error>,
) {
    #[cfg(all(feature = "simd", target_arch = "x86_64"))]
    if crate::simd::x86_64::lanes5(inputs, out, f) {
        return;
    }
    #[cfg(all(feature = "simd", target_arch = "aarch64"))]
    if crate::simd::aarch64::lanes5(inputs, out, f) {
        return;
    }
    let [a, b, c, d, e] = inputs;
    for ((((ca, cb), cc), (cd, ce)), co) in a
        .chunks(CHUNK)
        .zip(b.chunks(CHUNK))
        .zip(c.chunks(CHUNK))
        .zip(d.chunks(CHUNK).zip(e.chunks(CHUNK)))
        .zip(out.chunks_mut(CHUNK))
    {
        for ((((x, y), z), (u, v)), o) in ca.iter().zip(cb).zip(cc).zip(cd.iter().zip(ce)).zip(co) {
            *o = f(*x, *y, *z, *u, *v);
        }
    }
}
