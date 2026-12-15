//! SIMD lane kernels. The scalar kernels are the reference: a lane that the SIMD code does
//! not handle (an invalid input or an edge case) runs the scalar function.

use core::sync::atomic::{AtomicBool, Ordering};

#[cfg(target_arch = "x86_64")]
pub(crate) mod x86_64;

/// Set by the test hook: use the scalar kernel only.
static FORCE_SCALAR: AtomicBool = AtomicBool::new(false);

/// Forces the scalar kernel (`true`) or allows the SIMD kernel (`false`).
pub(crate) fn force_scalar(on: bool) {
    FORCE_SCALAR.store(on, Ordering::Relaxed);
}

/// The name of the kernel in use.
pub(crate) fn name() -> &'static str {
    if active() { "avx2" } else { "scalar" }
}

/// True when the processor has AVX2 and the hook does not force the scalar kernel.
pub(crate) fn active() -> bool {
    !FORCE_SCALAR.load(Ordering::Relaxed) && detected()
}

#[cfg(all(target_arch = "x86_64", feature = "std"))]
fn detected() -> bool {
    std::is_x86_feature_detected!("avx2")
}

#[cfg(not(all(target_arch = "x86_64", feature = "std")))]
fn detected() -> bool {
    false
}
