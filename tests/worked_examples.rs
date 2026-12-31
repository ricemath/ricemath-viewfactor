//! Executable checks for the worked examples page.

use std::{fs, path::Path};

fn code_blocks(markdown: &str, language: &str) -> Vec<String> {
    let mut blocks = Vec::new();
    let mut current = None;
    for line in markdown.lines() {
        if let Some(text) = current.as_mut() {
            if line == "```" {
                blocks.push(std::mem::take(text));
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

#[test]
fn worked_examples_match_the_rust_results() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let folder = root.join("docs/pages");
    if !folder.is_dir() {
        println!("docs/pages is absent from the unpacked crate; worked examples check skipped");
        return;
    }
    let page = fs::read_to_string(folder.join("examples.md")).unwrap();
    let rust = code_blocks(&page, "rust");
    let python = code_blocks(&page, "python");
    let shown = code_blocks(&page, "text");
    assert_eq!(rust.len(), 3, "one Rust block for each example");
    assert_eq!(python.len(), rust.len(), "one Python block for each example");
    assert_eq!(shown.len(), rust.len(), "one output block for each example");

    let outputs = [
        {
            use ricemath_viewfactor::{parallel_rectangles, reciprocity, summation_remainder};
            let f12 = parallel_rectangles(1.0_f64, 1.0, 1.0).unwrap();
            let f21 = reciprocity(f12, 1.0, 1.0).unwrap();
            let side = summation_remainder(&[f12]).unwrap() / 4.0;
            format!("F12 = {f12:.6}\nF21 = {f21:.6}\neach side face = {side:.6}\n")
        },
        {
            let factor = ricemath_viewfactor::parallel_strips(1.0_f64, 1.0).unwrap();
            format!("F12 = {factor:.6}\n")
        },
        {
            use ricemath_viewfactor::{cylinder_end_to_end, cylinder_end_to_side};
            let end = cylinder_end_to_end(1.0_f64, 1.0).unwrap();
            let side = cylinder_end_to_side(1.0_f64, 1.0).unwrap();
            format!("opposite end = {end:.6}\ncylinder side = {side:.6}\n")
        },
    ];
    assert_eq!(shown, outputs, "printed results must match the Rust functions");
}
