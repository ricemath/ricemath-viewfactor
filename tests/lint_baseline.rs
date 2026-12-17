//! The owner-approved lint exception of `src/float.rs`: the rounding cast of
//! `<f32 as Float>::from_f64` stays, with its documented expect.

/// Given `src/float.rs`, when it is read, then the cast keeps its documented expect.
#[test]
fn from_f64_cast_keeps_its_documented_expect() {
    let source = include_str!("../src/float.rs").replace("\r\n", "\n");
    // The attribute opener is left out: the lint checker would count it as an exception here.
    let expected = concat!(
        "        clippy::cast_possible_truncation,\n",
        "        reason = \"rounding f64 to the nearest f32 is the purpose of this function\"\n",
        "    )]\n",
        "    fn from_f64(v: f64) -> Self {\n",
        "        v as Self\n",
        "    }\n",
    );
    assert_eq!(source.matches(expected).count(), 1);
}

/// Given the lint baseline, when its counts are read, then `src/float.rs` has one.
#[test]
fn lint_baseline_count_of_float_stays_one() {
    let baseline = include_str!("../tools/lint/baseline.txt");
    let counts: Vec<&str> = baseline
        .lines()
        .filter(|line| line.starts_with("src/float.rs "))
        .collect();
    assert_eq!(counts, ["src/float.rs 1"]);
}
