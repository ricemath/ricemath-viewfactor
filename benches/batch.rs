//! Dependency-free batch timings. See `docs/benchmarks.md` for the build command.

#[cfg(test)]
mod tests {
    #[test]
    fn measured_table_covers_each_batch_and_size() -> Result<(), Box<dyn core::error::Error>> {
        // Given the document, when its table is read, then every case has three timings.
        let doc = std::fs::read_to_string("docs/benchmarks.md")?;
        assert!(doc.contains("| Function | Type | Elements | Scalar loop | Scalar batch | SIMD batch |\n|---|---|---:|---:|---:|---:|"));
        let mut rows = doc.lines().filter(|line| line.starts_with("| `"));
        for function in ["concentric_spheres", "reciprocity", "two_surface_exchange"] {
            for kind in ["f32", "f64"] {
                for size in [64, 1_000, 100_000] {
                    let row = rows.next().ok_or("missing measurement")?;
                    let mut cells = row.split('|').map(str::trim).skip(1);
                    assert_eq!(cells.next(), Some(format!("`{function}_batch`").as_str()));
                    assert_eq!(cells.next(), Some(kind));
                    assert_eq!(cells.next(), Some(size.to_string().as_str()));
                    for _ in 0..3 {
                        let value: f64 = cells.next().ok_or("missing timing")?.parse()?;
                        assert!(value.is_finite() && value > 0.0);
                    }
                    assert_eq!(cells.next(), Some(""));
                    assert_eq!(cells.next(), None);
                }
            }
        }
        assert_eq!(rows.next(), None);
        for text in [
            "rustc ",
            "Processor family:",
            "--features simd",
            "--bench batch",
            "--ignored --nocapture",
        ] {
            assert!(doc.contains(text), "missing {text}");
        }
        Ok(())
    }

    #[test]
    fn readme_explains_simd_and_equal_bits() -> Result<(), Box<dyn core::error::Error>> {
        // Given the README, when read, then it gives the feature switch and bit guarantee.
        let readme = std::fs::read_to_string("README.md")?;
        assert!(readme.contains("features = [\"simd\"]"));
        assert!(readme.contains("same bits"));
        assert!(readme.contains("docs/benchmarks.md"));
        Ok(())
    }
}

#[cfg(feature = "simd")]
mod program {
    use core::hint::black_box;
    use core::time::Duration;
    use ricemath_viewfactor::{Error, Float, batch, batch_kernel};
    use std::io::Write;
    use std::time::Instant;

    type Fallible<T> = Result<T, Box<dyn core::error::Error>>;

    fn measure(mut run: impl FnMut() -> Fallible<()>, repeats: u32) -> Fallible<Duration> {
        run()?;
        let mut samples = [Duration::ZERO; 5];
        for sample in &mut samples {
            let start = Instant::now();
            for _ in 0..repeats {
                run()?;
            }
            *sample = start.elapsed() / repeats;
        }
        samples.sort_unstable();
        samples
            .get(2)
            .copied()
            .ok_or_else(|| "missing median".into())
    }

    fn case<T: Float>(
        name: &str,
        kind: &str,
        values: [f64; 5],
        scalar: impl Fn([T; 5]) -> Result<T, Error>,
        batch_call: impl Fn([&[T]; 5], &mut [Result<T, Error>]) -> Result<(), batch::BatchError>,
    ) -> Fallible<()> {
        for size in [64_u32, 1_000, 100_000] {
            // All inputs are valid. Vary every lane; prepare and allocate before timing.
            let inputs = values.map(|value| {
                (0..size)
                    .map(|i| T::from_f64(value * (1.0 + f64::from(i % 17) / 128.0)))
                    .collect::<Vec<_>>()
            });
            let slices = inputs.each_ref().map(Vec::as_slice);
            let mut out = vec![Ok(T::ZERO); usize::try_from(size)?];
            let scalar_loop = |slices: [&[T]; 5], out: &mut [Result<T, Error>]| {
                let [a, b, c, d, e] = slices;
                for (((((a, b), c), d), e), o) in a.iter().zip(b).zip(c).zip(d).zip(e).zip(out) {
                    *o = scalar([*a, *b, *c, *d, *e]);
                }
            };
            scalar_loop(slices, &mut out);
            assert!(out.iter().all(Result::is_ok));
            let expected: Vec<_> = out
                .iter()
                .map(|x| x.map(|v| v.to_f64().to_bits()))
                .collect();
            let repeats = (1_000_000 / size).max(10);
            let direct = measure(
                || {
                    scalar_loop(black_box(slices), &mut out);
                    black_box(&out);
                    Ok(())
                },
                repeats,
            )?;
            let mut times = [direct, Duration::ZERO, Duration::ZERO];
            for (force, slot) in [true, false].into_iter().zip(times.iter_mut().skip(1)) {
                batch::force_scalar_kernel(force);
                assert_eq!(batch_kernel() == "scalar", force);
                batch_call(slices, &mut out)?;
                assert!(
                    out.iter()
                        .map(|x| x.map(|v| v.to_f64().to_bits()))
                        .eq(expected.iter().copied())
                );
                *slot = measure(
                    || {
                        batch_call(black_box(slices), &mut out)?;
                        black_box(&out);
                        Ok(())
                    },
                    repeats,
                )?;
            }
            let [direct, scalar_batch, simd_batch] =
                times.map(|t| t.as_secs_f64() * 1e9 / f64::from(size));
            writeln!(
                std::io::stdout().lock(),
                "| `{name}_batch` | {kind} | {size} | {direct:.3} | {scalar_batch:.3} | {simd_batch:.3} |"
            )?;
        }
        Ok(())
    }

    fn cases<T: Float>(name: &str, kind: &str) -> Fallible<()> {
        match name {
            "concentric_spheres" => case::<T>(
                name,
                kind,
                [1.0, 3.0, 1.0, 1.0, 1.0],
                |[a, b, _, _, _]| ricemath_viewfactor::concentric_spheres(a, b),
                |[a, b, _, _, _], o| batch::concentric_spheres_batch(a, b, o),
            ),
            "reciprocity" => case::<T>(
                name,
                kind,
                [0.3, 1.0, 3.0, 1.0, 1.0],
                |[a, b, c, _, _]| ricemath_viewfactor::reciprocity(a, b, c),
                |[a, b, c, _, _], o| batch::reciprocity_batch(a, b, c, o),
            ),
            "two_surface_exchange" => case::<T>(
                name,
                kind,
                [0.5, 0.7, 1.0, 3.0, 0.3],
                |[a, b, c, d, e]| {
                    ricemath_viewfactor::relations::two_surface_exchange(a, b, c, d, e)
                },
                batch::two_surface_exchange_batch,
            ),
            _ => Err("unknown batch function".into()),
        }
    }

    pub(super) fn run() -> Fallible<()> {
        if batch_kernel() == "scalar" {
            return Err(
                "SIMD is unavailable: build with --features simd on AVX2 or AArch64".into(),
            );
        }
        writeln!(
            std::io::stdout().lock(),
            "Kernel: {}\n\n| Function | Type | Elements | Scalar loop | Scalar batch | SIMD batch |\n|---|---|---:|---:|---:|---:|",
            batch_kernel()
        )?;
        for name in ["concentric_spheres", "reciprocity", "two_surface_exchange"] {
            cases::<f32>(name, "f32")?;
            cases::<f64>(name, "f64")?;
        }
        Ok(())
    }
}

#[cfg(feature = "simd")]
#[test]
#[ignore = "timing run: cargo bench --features simd --bench batch -- --test --ignored --nocapture"]
fn benchmark() -> Result<(), Box<dyn core::error::Error>> {
    program::run()
}
