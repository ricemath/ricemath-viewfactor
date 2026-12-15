//! Dependency-free batch timings. See `docs/benchmarks.md` for the build command.

#[cfg(test)]
mod tests {
    #[test]
    fn measured_table_covers_each_batch_and_size() -> Result<(), Box<dyn core::error::Error>> {
        // Given the document, when its table is read, then every case has three timings.
        let doc = std::fs::read_to_string("docs/benchmarks.md")?;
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
        for text in ["rustc ", "Processor family:", "--features simd", "benches/batch.rs", "target/batch-bench"] {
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
