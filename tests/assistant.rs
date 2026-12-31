//! Acceptance checks for the assistant catalog and its Python package resource.

use std::process::Command;

#[test]
fn assistant_catalog_and_package_resource() {
    let root = env!("CARGO_MANIFEST_DIR");
    let result = Command::new("python3")
        .current_dir(root)
        .env("PYTHONPATH", "python")
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .arg("tests/assistant/test_assistant.py")
        .output()
        .expect("run assistant acceptance checks");
    assert!(
        result.status.success(),
        "assistant acceptance failed: {}{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}
