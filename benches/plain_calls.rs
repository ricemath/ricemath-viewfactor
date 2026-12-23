//! Plain scalar timing baseline. Run the ignored test in release benchmark mode.
use core::hint::black_box;
use ricemath_viewfactor::{Error, Float};
use std::{io::Write, time::Instant};

fn measure<T: Float>(
    kind: &str,
    name: &str,
    mut run: impl FnMut() -> Result<T, Error>,
) -> Result<(), Box<dyn core::error::Error>> {
    const CALLS: u32 = 100_000;
    black_box(run()?);
    let mut samples = [0.0; 7];
    for sample in &mut samples {
        let start = Instant::now();
        for _ in 0..CALLS {
            black_box(run()?);
        }
        *sample = start.elapsed().as_secs_f64() * 1e9 / f64::from(CALLS);
    }
    samples.sort_by(f64::total_cmp);
    writeln!(
        std::io::stdout().lock(),
        "{name} {kind} {:.3} ns/call",
        samples.get(3).ok_or("no median")?
    )?;
    Ok(())
}

fn timings<T: Float>(kind: &str) -> Result<(), Box<dyn core::error::Error>> {
    measure(kind, "parallel_rectangles", || {
        ricemath_viewfactor::parallel_rectangles(
            black_box(T::ONE),
            black_box(T::TWO),
            black_box(T::ONE),
        )
    })?;
    measure(kind, "coaxial_disks", || {
        ricemath_viewfactor::coaxial_disks(black_box(T::ONE), black_box(T::TWO), black_box(T::ONE))
    })?;
    measure(kind, "reciprocity", || {
        ricemath_viewfactor::reciprocity(black_box(T::HALF), black_box(T::ONE), black_box(T::TWO))
    })
}

#[test]
#[ignore = "explicit timing run; timings depend on system load"]
fn plain_calls() -> Result<(), Box<dyn core::error::Error>> {
    timings::<f64>("f64")?;
    timings::<f32>("f32")
}
