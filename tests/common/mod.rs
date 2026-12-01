//! The fixture reader and the replay helper, shared by every test file (`mod common;`).
//!
//! [`replay`] runs one function over all its rows of `tests/fixtures/values.tsv` (f64) or
//! `values_f32.tsv` (f32). The rules of the routes O and X are written in the header of each
//! fixture file and in the doc of [`replay`]. The helper collects every failed check and
//! panics at the end with the text `failed rows` and the list. `tests/replay_guard.rs`
//! proves that the helper rejects wrong results.
//!
//! A function under test is given as a closure `|args|`: `args` holds the numeric arguments
//! `a1` .. `a9` of the row (those that are not `-`) in the order of the signature. Examples:
//! `|a| parallel_rectangles(a[0], a[1], a[2])`, `|a| summation_remainder(a)` (the slice
//! items), and for two rectangles and a distance
//! `|a| parallel_rectangles_offset(rect(&a[0..4]), rect(&a[4..8]), a[8])`.
//!
//! Every item here is used by [`replay`], so no test file that uses [`replay`] has dead code
//! of this module (lint standard v1 has no `allow`).

use std::fs;
use std::path::PathBuf;

use ricemath_viewfactor::{Error, Float};

/// The names of the argument columns.
const ARGS: [&str; 9] = ["a1", "a2", "a3", "a4", "a5", "a6", "a7", "a8", "a9"];

/// One fixture file: the column names and the data rows (the header lines `#` are skipped).
pub(crate) struct Table {
    pub(crate) name: String,
    pub(crate) columns: Vec<String>,
    pub(crate) rows: Vec<Vec<String>>,
}

impl Table {
    /// Reads `tests/fixtures/values.tsv` (f64) or `values_f32.tsv` (f32).
    pub(crate) fn read<T: Float>() -> Self {
        let name = if T::MANTISSA_DIGITS == 53 {
            "values.tsv"
        } else {
            "values_f32.tsv"
        };
        let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
            .iter()
            .collect();
        let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        let columns: Vec<String> = lines
            .next()
            .unwrap_or_else(|| panic!("{name}: no column line"))
            .split('\t')
            .map(str::to_string)
            .collect();
        let rows: Vec<Vec<String>> = lines
            .map(|l| {
                let f: Vec<String> = l.split('\t').map(str::to_string).collect();
                assert_eq!(f.len(), columns.len(), "{name}: bad row {l:?}");
                f
            })
            .collect();
        Self {
            name: name.to_string(),
            columns,
            rows,
        }
    }

    /// The index of a column.
    pub(crate) fn col(&self, column: &str) -> usize {
        self.columns
            .iter()
            .position(|c| c == column)
            .unwrap_or_else(|| panic!("{}: no column {column}", self.name))
    }
}

/// A number field (`nan`, `inf`, `-inf` and shortest round-trip decimal text).
pub(crate) fn num(field: &str) -> f64 {
    field
        .parse()
        .unwrap_or_else(|e| panic!("bad number {field:?}: {e}"))
}

/// An optional number field (`-` is none).
pub(crate) fn opt(field: &str) -> Option<f64> {
    (field != "-").then(|| num(field))
}

/// The numeric arguments of a row, in the order of the signature: `a1` .. `a9` (each one
/// only when its field is not `-`), rounded to `T` (exact: the f32 file holds f32 values).
pub(crate) fn args<T: Float>(t: &Table, r: &[String]) -> Vec<T> {
    ARGS.iter()
        .filter_map(|c| opt(&r[t.col(c)]).map(T::from_f64))
        .collect()
}

/// What a replay did. A test compares the counts with the numbers of the fixture.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Report {
    /// The rows of the function.
    pub(crate) rows: usize,
    /// The rows that must give an error (`NoValue` or `InvalidInput`).
    pub(crate) error_rows: usize,
    /// The rows with a route X value.
    pub(crate) x_rows: usize,
    /// The largest error of route O, in units of `eps * scale` of its row (the bound is `k`).
    pub(crate) worst: f64,
}

/// The checks of one error row; a failure is pushed to `failures`.
fn check_error_row<T: Float>(
    at: &str,
    error: &str,
    got: &Result<T, Error>,
    failures: &mut Vec<String>,
) {
    let ok = match error.strip_prefix("InvalidInput:") {
        Some(want) => matches!(got, Err(Error::InvalidInput { name, .. }) if *name == want),
        None => matches!(got, Err(Error::NoValue { .. })),
    };
    if !ok {
        failures.push(format!("{at}: expected {error}, got {got:?}"));
    }
}

/// Replays every row of `function` through `f(args)`.
///
/// - Column `error`: `NoValue` must give `Error::NoValue`; `InvalidInput:<name>` must give
///   `Error::InvalidInput` with that name.
/// - Route O, other rows: `|y - o| <= k * eps * scale` for the value `y`.
/// - Route X: `|y - x| <= k * eps * scale + |x - o|` where the row has an `x`.
pub(crate) fn replay<T: Float, F: Fn(&[T]) -> Result<T, Error>>(function: &str, f: F) -> Report {
    let t = Table::read::<T>();
    let (fc, ec, oc, sc, kc, xc) = (
        t.col("function"),
        t.col("error"),
        t.col("o"),
        t.col("scale"),
        t.col("k"),
        t.col("x"),
    );
    let mut report = Report::default();
    let mut failures = Vec::new();
    for r in t.rows.iter().filter(|r| r[fc] == function) {
        report.rows += 1;
        let a = args::<T>(&t, r);
        let at = format!(
            "{} {function} args={:?}",
            t.name,
            a.iter().map(|v| v.to_f64()).collect::<Vec<_>>()
        );
        let got = f(&a);
        if r[ec] != "-" {
            report.error_rows += 1;
            check_error_row(&at, &r[ec], &got, &mut failures);
            continue;
        }
        let y = match got {
            Ok(v) => v.to_f64(),
            Err(err) => {
                failures.push(format!("{at}: expected a value, got the error {err:?}"));
                continue;
            }
        };
        let o = num(&r[oc]);
        let unit = T::EPSILON.to_f64() * num(&r[sc]);
        let bound = num(&r[kc]) * unit;
        if unit > 0.0 {
            report.worst = report.worst.max((y - o).abs() / unit);
        }
        if (y - o).abs() > bound || y.is_nan() {
            failures.push(format!(
                "{at}: route O: got {y:e}, oracle {o:e}, error {:e}, bound {bound:e}",
                (y - o).abs()
            ));
        }
        if let Some(x) = opt(&r[xc]) {
            report.x_rows += 1;
            if (y - x).abs() > bound + (x - o).abs() || y.is_nan() {
                failures.push(format!("{at}: route X: got {y:e}, scipy {x:e}"));
            }
        }
    }
    assert!(report.rows > 0, "{}: no rows of {function}", t.name);
    assert!(
        report.error_rows <= report.rows
            && report.x_rows <= report.rows
            && report.worst.is_finite(),
        "{}: inconsistent report {report:?}",
        t.name
    );
    assert!(
        failures.is_empty(),
        "{}: {} failed rows:\n{}",
        t.name,
        failures.len(),
        failures.join("\n")
    );
    report
}
