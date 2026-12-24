//! Guide page for numbers with an uncertainty, README section and functions.md lines.
//! Given the page, when the Rust example runs, then its output is the output on the page.

use ricemath_viewfactor::parallel_rectangles;
use ricemath_viewfactor::rectangle_pairs::parallel_rectangles_u;
use ricemath_viewfactor::uncertain::Measured;
use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{}", env!("CARGO_MANIFEST_DIR"), path)).expect("page exists")
}

const GUIDE: &str = "docs/guide/numbers-with-an-uncertainty.md";

#[test]
fn rust_example_output_is_the_page_output() {
    let page = read(GUIDE);
    let side = Measured::new(1.0_f64, 0.01).unwrap();
    let r = parallel_rectangles_u(side, side, Measured::exact(1.0)).unwrap();
    let plain = parallel_rectangles(1.0_f64, 1.0, 1.0).unwrap();
    assert_eq!(plain.to_bits(), r.value.to_bits());
    let out = format!(
        "plain: {plain:.6}\nuncertain: {:.6} +/- {:.6}\n",
        r.value, r.std_dev
    );
    assert!(page.contains(&format!("```text\n{out}```")), "{out}");
    // The Java output on the page is the output of java/README.md, which the gate runs.
    let java = read("java/README.md");
    assert!(java.contains("uncertain: 0.199825 +- 0.001858"));
    assert!(page.contains("plain: 0.199825\nuncertain: 0.199825 +- 0.001858\n"));
}

#[test]
fn warning_output_is_the_page_output() {
    let m = |v, u| Measured::new(v, u).unwrap();
    let w = parallel_rectangles_u(m(1.0_f64, 0.6), m(1.0, 0.01), Measured::exact(1.0)).unwrap();
    let text = format!(
        "{:.6} +/- {:.6} (warning: {})",
        w.value,
        w.std_dev,
        w.warning.unwrap()
    );
    assert!(read(GUIDE).contains(&text), "{text}");
}

#[test]
fn second_section_and_plain_first() {
    let page = read(GUIDE);
    let heads: Vec<&str> = page.lines().filter(|l| l.starts_with("## ")).collect();
    assert_eq!(heads[1], "## Without uncertainty nothing changes");
    let plain = page.find("Plain call:").unwrap();
    let unc = page.find("Uncertain call:").unwrap();
    assert!(plain < unc);
    let js = &page[page.find("### JavaScript").unwrap()..];
    assert!(js[..300].contains("independent"));
    assert!(page.contains("first order"));
    let idx = read("docs/guide/index.md");
    assert!(idx.contains("numbers-with-an-uncertainty.md"));
}

#[test]
fn readme_plain_call_first() {
    let readme = read("README.md");
    let at = readme.find("## Numbers with an uncertainty").unwrap();
    let before = readme[..at].to_lowercase();
    assert!(!before.contains("uncertain") && !before.contains("std_dev"));
    let sec = readme[at..].split("\n## ").next().unwrap();
    assert!(sec.contains(GUIDE) && sec.contains("parallel_rectangles_u"));
    assert!(sec.lines().count() <= 14);
}

#[test]
fn functions_page_names_the_uncertain_form() {
    let page = read("docs/pages/functions.md");
    for sec in page.split("\n### ").skip(1) {
        let name = sec.split(['\n', '`']).next().unwrap();
        let sec = sec.split("\n## ").next().unwrap();
        assert!(sec.contains("**Uncertain form:**"), "{name}");
    }
}
