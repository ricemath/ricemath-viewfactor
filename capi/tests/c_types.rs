//! The optional uncertainty header: frozen layouts, shared guards, note text, both headers.
use ricemath_viewfactor_capi::rm_viewfactor_note_text;
use std::ffi::CStr;
use std::path::{Path, PathBuf};
#[cfg(unix)]
use std::process::Command;

#[cfg(unix)]
#[path = "tool_present/mod.rs"]
mod tool_present;
#[cfg(unix)]
use tool_present::tool_present;

type Fallible = Result<(), Box<dyn core::error::Error>>;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

#[cfg(unix)]
fn output(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("rm_c_types_{}_{name}", std::process::id()))
}

#[cfg(unix)]
fn compile(compiler: &str, args: &[&str], src: &str, name: &str) -> Fallible {
    let r = root();
    let status = Command::new(compiler)
        .args(args)
        .arg("-I")
        .arg(r.join("capi/include"))
        .arg("-I")
        .arg(r.join("capi/tests"))
        .arg(r.join("tests/c_types").join(src))
        .arg("-o")
        .arg(output(name))
        .status()?;
    assert!(status.success(), "{compiler} failed for {name}");
    Ok(())
}

fn text(note: i32) -> String {
    // SAFETY: the function returns a static NUL-terminated string.
    unsafe { CStr::from_ptr(rm_viewfactor_note_text(note)) }
        .to_string_lossy()
        .into_owned()
}

#[test]
#[cfg(unix)]
fn plain_header_unchanged_and_standalone() -> Fallible {
    // Given the plain header, when compiled alone, then it needs no uncertainty types.
    let plain = std::fs::read_to_string(root().join("capi/include/ricemath_viewfactor.h"))?;
    assert!(!plain.contains("rm_measured") && !plain.contains("note_text"));
    if !tool_present("cc", "--version") {
        return Ok(());
    }
    compile(
        "cc",
        &["-std=c99", "-Wall", "-Wextra", "-Werror", "-c"],
        "plain.c",
        "plain",
    )
}

#[test]
#[cfg(unix)]
fn frozen_layouts_c99() -> Fallible {
    // Given the four types, when a C99 program checks size and offsets, then they match.
    if !tool_present("cc", "--version") {
        return Ok(());
    }
    compile(
        "cc",
        &["-std=c99", "-Wall", "-Wextra", "-Wpedantic", "-Werror"],
        "layout.c",
        "layout",
    )?;
    assert!(Command::new(output("layout")).status()?.success());
    Ok(())
}

#[test]
#[cfg(unix)]
fn shared_guards_c_and_cpp_both_orders() -> Fallible {
    // Given a second header with the same guards, when both orders compile in C and C++, then no clash.
    if !(tool_present("cc", "--version") && tool_present("c++", "--version")) {
        return Ok(());
    }
    for (i, order) in [None, Some("-DORDER_FIRST")].iter().enumerate() {
        let mut c = vec!["-std=c99", "-Wall", "-Wextra", "-Werror"];
        let mut cpp = vec!["-std=c++11", "-x", "c++", "-Wall", "-Wextra", "-Werror"];
        if let Some(flag) = order {
            c.push(flag);
            cpp.push(flag);
        }
        compile("cc", &c, "share.c", &format!("c{i}"))?;
        compile("c++", &cpp, "share.c", &format!("cpp{i}"))?;
        assert!(Command::new(output(&format!("c{i}"))).status()?.success());
        assert!(Command::new(output(&format!("cpp{i}"))).status()?.success());
    }
    Ok(())
}

#[test]
fn note_text_decodes_notes_statically() {
    // Given note 0 and encoded notes, when decoded repeatedly, then text is stable and static.
    assert_eq!(text(0), "no warning");
    assert_eq!(text(1), "near_limit");
    assert_eq!(text(2), "unavailable");
    assert_eq!(text(1 + 256), "near_limit: input 0");
    assert_eq!(text(2 + 256 * 3), "unavailable: input 2");
    assert_eq!(text(7), "unknown note");
    assert_eq!(
        rm_viewfactor_note_text(2 + 256),
        rm_viewfactor_note_text(2 + 256)
    );
}

#[test]
fn both_headers_declare_exported_symbols() -> Fallible {
    // Given both headers and the source, when checked, then every exported name is declared.
    let plain = std::fs::read_to_string(root().join("capi/include/ricemath_viewfactor.h"))?;
    let extra =
        std::fs::read_to_string(root().join("capi/include/ricemath_viewfactor_uncertain.h"))?;
    let src = std::fs::read_to_string(root().join("capi/src/lib.rs"))?;
    let all = format!("{plain}\n{extra}");
    let mut seen = 0;
    for rest in src.split("pub extern \"C\" fn ").skip(1) {
        let name = rest.split('(').next().ok_or("name")?;
        if name.starts_with("rm_viewfactor_") {
            assert!(all.contains(&format!("{name}(")), "{name} undeclared");
            seen += 1;
        }
    }
    assert!(seen > 3);
    assert!(
        extra.contains("rm_viewfactor_note_text") && !plain.contains("rm_viewfactor_note_text")
    );
    Ok(())
}
