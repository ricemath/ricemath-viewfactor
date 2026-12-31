//! Checks the documentation reader's boundary between generated and handwritten functions.

use std::fs;
use std::path::Path;
use std::process::Command;

#[test]
fn documentation_reader_skips_only_generated_sources() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("tools/lint/check_fn_docs.py");
    if !script.is_file() {
        eprintln!("skipped: tools/lint/check_fn_docs.py is not in this package");
        return;
    }
    let dir = std::env::temp_dir().join(format!(
        "viewfactor-number-form-docs-{}",
        std::process::id()
    ));
    fs::create_dir_all(dir.join("src/generated")).unwrap();
    fs::write(
        dir.join("src/generated/forms.rs"),
        "pub fn sample_f32() {}\npub fn sample_ratio() {}\n",
    )
    .unwrap();
    let run = || {
        Command::new("python3")
            .arg("-I")
            .arg(&script)
            .current_dir(&dir)
            .output()
            .expect("documentation check must start")
    };

    // Given generated wrappers, when the reader runs, then inherited docs need no sections.
    let output = run();
    assert!(output.status.success(), "{output:?}");

    // Given handwritten functions, including form suffixes, missing sections must still fail.
    for name in ["sample", "sample_f32", "sample_ratio"] {
        fs::write(
            dir.join("src/handwritten.rs"),
            format!("pub fn {name}() -> Result<(), E> {{ Ok(()) }}\n"),
        )
        .unwrap();
        let output = run();
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        let message = String::from_utf8_lossy(&output.stdout);
        assert!(message.contains(&format!(
            "{name}: missing # Usage, # Examples, # See also, # Errors"
        )));
        assert!(!message.contains("src/generated"), "{message}");
    }

    // Given all required sections, when the reader runs, then handwritten code passes.
    fs::write(
        dir.join("src/handwritten.rs"),
        "/// # Usage\n/// # Examples\n/// # See also\n/// # Errors\npub fn sample() -> Result<(), E> { Ok(()) }\n",
    )
    .unwrap();
    let output = run();
    fs::remove_dir_all(&dir).unwrap();
    assert!(output.status.success(), "{output:?}");
}
