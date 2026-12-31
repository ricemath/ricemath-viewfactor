//! Executable checks for the worked examples page.

use core::{cell::RefCell, fmt::Write as _};
use std::{fs, path::Path};

thread_local! {
    static OUTPUT: RefCell<String> = const { RefCell::new(String::new()) };
}

fn take_output() -> String {
    OUTPUT.with(RefCell::take)
}

macro_rules! println {
    ($($arg:tt)*) => {
        OUTPUT.with(|out| writeln!(out.borrow_mut(), $($arg)*).unwrap())
    };
}

fn code_blocks(markdown: &str, language: &str) -> Vec<String> {
    let mut blocks: Vec<String> = Vec::new();
    let mut current: Option<String> = None;
    for line in markdown.lines() {
        if let Some(text) = current.as_mut() {
            if line == "```" {
                blocks.push(core::mem::take(text));
                current = None;
            } else {
                text.push_str(line);
                text.push('\n');
            }
        } else if line == format!("```{language}") {
            current = Some(String::new());
        }
    }
    blocks
}

// BEGIN GENERATED WORKED EXAMPLES: a verbatim copy of each Rust block

fn example_0() -> String {
    use ricemath_viewfactor::{parallel_rectangles, reciprocity, summation_remainder};

    let f12 = parallel_rectangles(1.0_f64, 1.0, 1.0).unwrap();
    let f21 = reciprocity(f12, 1.0, 1.0).unwrap();
    let side = summation_remainder(&[f12]).unwrap() / 4.0;
    println!("F12 = {f12:.6}");
    println!("F21 = {f21:.6}");
    println!("each side face = {side:.6}");
    take_output()
}

fn example_1() -> String {
    use ricemath_viewfactor::parallel_strips;

    let factor = parallel_strips(1.0_f64, 1.0).unwrap();
    println!("F12 = {factor:.6}");
    take_output()
}

fn example_2() -> String {
    use ricemath_viewfactor::{cylinder_end_to_end, cylinder_end_to_side};

    let end = cylinder_end_to_end(1.0_f64, 1.0).unwrap();
    let side = cylinder_end_to_side(1.0_f64, 1.0).unwrap();
    println!("opposite end = {end:.6}");
    println!("cylinder side = {side:.6}");
    take_output()
}

// END GENERATED WORKED EXAMPLES

#[test]
fn worked_examples_match_the_rust_results() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let folder = root.join("docs/pages");
    if !folder.is_dir() {
        println!("docs/pages is absent from the unpacked crate; worked examples check skipped");
        return;
    }
    let page = fs::read_to_string(folder.join("examples.md")).unwrap();
    let readme = fs::read_to_string(root.join("README.md")).unwrap();
    let page_link =
        "https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/pages/examples.md";
    assert!(readme.contains(&format!("[worked examples]({page_link})")));
    assert!(readme.find("## Install").unwrap() < readme.find(page_link).unwrap());
    let rust = code_blocks(&page, "rust");
    let python = code_blocks(&page, "python");
    let shown = code_blocks(&page, "text");
    let runs: [fn() -> String; 3] = [example_0, example_1, example_2];
    assert_eq!(rust.len(), runs.len(), "one Rust block for each example");
    assert_eq!(
        python.len(),
        runs.len(),
        "one Python block for each example"
    );
    assert_eq!(shown.len(), runs.len(), "one output block for each example");
    let expected_python = [
        r#"import pyrmathviewfactor as vf

f12 = vf.parallel_rectangles(1.0, 1.0, 1.0)
f21 = vf.reciprocity(f12, 1.0, 1.0)
side = vf.summation_remainder([f12]) / 4.0
print(f"F12 = {f12:.6f}")
print(f"F21 = {f21:.6f}")
print(f"each side face = {side:.6f}")
"#,
        r#"import pyrmathviewfactor as vf

factor = vf.parallel_strips(1.0, 1.0)
print(f"F12 = {factor:.6f}")
"#,
        r#"import pyrmathviewfactor as vf

end = vf.cylinder_end_to_end(1.0, 1.0)
side = vf.cylinder_end_to_side(1.0, 1.0)
print(f"opposite end = {end:.6f}")
print(f"cylinder side = {side:.6f}")
"#,
    ];
    assert_eq!(
        python, expected_python,
        "Python examples must retain checked inputs and outputs"
    );

    let tests = include_str!("worked_examples.rs");
    for (i, ((program, expected), run)) in rust.iter().zip(&shown).zip(runs).enumerate() {
        let indented: String = program
            .lines()
            .map(|line| {
                if line.is_empty() {
                    "\n".to_owned()
                } else {
                    format!("    {line}\n")
                }
            })
            .collect();
        assert!(
            tests.contains(&indented),
            "Rust block {i} must be copied verbatim"
        );
        assert_eq!(&run(), expected, "printed result of Rust block {i}");
    }
}
