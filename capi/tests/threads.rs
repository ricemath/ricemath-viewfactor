//! Concurrent C calls preserve each row's code, output bits, and caller-owned error detail.
#[cfg(test)]
mod thread_tests {
    use ricemath_viewfactor_capi::*;
    use std::sync::Barrier;

    const VALUES: &str = include_str!("../../tests/fixtures/values.tsv");

    fn rows() -> Vec<(&'static str, Vec<f64>, &'static str)> {
        let mut lines = VALUES.lines().filter(|l| !l.starts_with('#'));
        let cols: Vec<_> = lines.next().expect("columns").split('\t').collect();
        let col = |n: &str| cols.iter().position(|c| *c == n).expect(n);
        let mut rows = Vec::new();
        for line in lines {
            let fields: Vec<_> = line.split('\t').collect();
            let name = fields[col("function")];
            if !matches!(
                name,
                "parallel_rectangles"
                    | "reciprocity"
                    | "summation_remainder"
                    | "parallel_rectangles_offset"
            ) {
                continue;
            }
            let args = (1..=9)
                .map(|i| fields[col(&format!("a{i}"))])
                .filter(|s| *s != "-")
                .map(|s| s.parse().expect(s))
                .collect();
            rows.push((name, args, fields[col("error")]));
        }
        rows
    }

    fn call(name: &str, a: &[f64]) -> (i32, u64, RmViewfactorErrorDetail) {
        let mut out = -777.25_f64;
        let mut detail = RmViewfactorErrorDetail {
            code: 99,
            set: 7,
            expected: 1,
            found: 2,
            index: 3,
            expected_value: 4.0,
            found_value: 5.0,
            field: [7; 32],
            reason: [9; 128],
        };
        let code = match name {
            "parallel_rectangles" => {
                // SAFETY: out and detail are separate live values.
                unsafe {
                    rm_viewfactor_parallel_rectangles(
                        a[0],
                        a[1],
                        a[2],
                        &raw mut out,
                        &raw mut detail,
                    )
                }
            }
            "reciprocity" => {
                // SAFETY: out and detail are separate live values.
                unsafe {
                    rm_viewfactor_reciprocity(a[0], a[1], a[2], &raw mut out, &raw mut detail)
                }
            }
            "summation_remainder" => {
                // SAFETY: a is a live slice, and out and detail are separate live values.
                unsafe {
                    rm_viewfactor_summation_remainder(
                        a.as_ptr(),
                        a.len(),
                        &raw mut out,
                        &raw mut detail,
                    )
                }
            }
            "parallel_rectangles_offset" => {
                let rect = |s: &[f64]| RmViewfactorRect {
                    x0: s[0],
                    x1: s[1],
                    y0: s[2],
                    y1: s[3],
                };
                let (r1, r2) = (rect(&a[..4]), rect(&a[4..8]));
                // SAFETY: rectangles, out and detail are separate live values.
                unsafe {
                    rm_viewfactor_parallel_rectangles_offset(
                        &raw const r1,
                        &raw const r2,
                        a[8],
                        &raw mut out,
                        &raw mut detail,
                    )
                }
            }
            _ => panic!("unknown function {name}"),
        };
        (code, out.to_bits(), detail)
    }

    #[test]
    fn concurrent_calls_match_single_thread() {
        let rows = rows();
        assert_eq!(rows.len(), 205);
        let baseline: Vec<_> = rows
            .iter()
            .map(|(name, args, _)| call(name, args))
            .collect();
        for name in [
            "parallel_rectangles",
            "reciprocity",
            "summation_remainder",
            "parallel_rectangles_offset",
        ] {
            for kind in ["-", "InvalidInput"] {
                assert!(
                    rows.iter()
                        .any(|(n, _, e)| *n == name && e.starts_with(kind)),
                    "{name}: missing {kind}"
                );
            }
        }
        for name in ["reciprocity", "summation_remainder"] {
            assert!(
                rows.iter().any(|(n, _, e)| *n == name && *e == "NoValue"),
                "{name}: missing NoValue"
            );
        }
        for ((name, _, error), (code, _, detail)) in rows.iter().zip(&baseline) {
            let kind = if *error == "-" {
                0
            } else if *error == "NoValue" {
                2
            } else {
                1
            };
            assert_eq!(code & 255, kind, "{name} {error}");
            assert_eq!(detail.code, *code);
        }
        let barrier = Barrier::new(4);
        std::thread::scope(|scope| {
            for worker in 0..4 {
                let (rows, baseline, barrier) = (&rows, &baseline, &barrier);
                scope.spawn(move || {
                    barrier.wait();
                    for round in 0..3 {
                        for offset in 0..rows.len() {
                            let i = (worker * rows.len() / 4 + offset) % rows.len();
                            let (name, args, _) = &rows[i];
                            assert_eq!(
                                call(name, args),
                                baseline[i],
                                "worker {worker} round {round} row {i}: {name}"
                            );
                        }
                    }
                });
            }
        });
        println!(
            "threads: {} baseline rows, {} concurrent calls (4 threads, 3 rounds)",
            rows.len(),
            rows.len() * 12
        );
    }
}
