//! Run the assistant acceptance checks through the public Python package.

use std::process::Command;

#[test]
fn catalog_examples_search_and_package_resource() -> Result<(), std::io::Error> {
    let output = Command::new("python3")
        .env("PYTHONPATH", "python")
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .arg("tests/assistant/test_assistant.py")
        .output()?;
    assert!(
        output.status.success(),
        "assistant acceptance failed: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(())
}
