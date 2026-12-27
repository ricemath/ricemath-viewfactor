//! Wheel workflow guards for staged project licence files.

use std::fs;
use std::path::Path;

fn has_wheel_commands(text: &str) -> bool {
    let lines: Vec<&str> = text.lines().collect();
    let mut builds = 0;
    for (index, line) in lines.iter().enumerate() {
        if !line.contains("maturin build") {
            continue;
        }
        builds += 1;
        let step_start = lines[..index]
            .iter()
            .rposition(|candidate| {
                candidate.trim_start().starts_with("- name:")
                    || candidate.trim_start().starts_with("- uses:")
            })
            .unwrap_or(0);
        if !lines[step_start..index]
            .iter()
            .any(|candidate| candidate.contains("tools/python/stage_licences.sh"))
        {
            return false;
        }
    }
    if builds == 0 {
        return false;
    }

    for job in ["wheels:", "freethreaded:"] {
        let Some(start) = lines.iter().position(|line| line.trim() == job) else {
            continue;
        };
        let end = lines[start + 1..]
            .iter()
            .position(|line| line.starts_with("  ") && !line.starts_with("    "))
            .map_or(lines.len(), |offset| start + 1 + offset);
        let block = &lines[start..end];
        if !block.iter().any(|line| line.contains("maturin build")) {
            continue;
        }
        let Some(upload) = block
            .iter()
            .position(|line| line.contains("actions/upload-artifact@"))
        else {
            return false;
        };
        if !block[..upload]
            .iter()
            .any(|line| line.contains("check_wheel_licences.py"))
        {
            return false;
        }
    }
    true
}

#[test]
fn each_wheel_build_stages_and_checks_licences_before_upload() {
    let workflow = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows/wheels.yml");
    let text = fs::read_to_string(workflow).expect("wheel workflow must be readable");
    assert!(has_wheel_commands(&text));

    let changed_copy = text.replacen(
        "tools/python/stage_licences.sh",
        "tools/python/missing.sh",
        1,
    );
    assert_ne!(changed_copy, text);
    assert!(!has_wheel_commands(&changed_copy));
}
