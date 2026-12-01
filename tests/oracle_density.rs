//! The documentation of the dense fixture option of the generator.

#[test]
fn oracle_readme_describes_density_and_out() {
    let readme = include_str!("../tools/oracle/README.md");
    assert!(readme.contains("`--density K --out DIR`"));
    assert!(readme.contains("`--out` is"));
}
