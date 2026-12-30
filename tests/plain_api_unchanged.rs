//! Plain API compatibility contract. Regenerate explicitly with:
//! `python3 -I tools/oracle/gen_plain_api.py --write`
//! The normal tests only read data; new functions may be added without removing old pins.
use ricemath_viewfactor::{Error, Float, Rect};
use std::{collections::BTreeMap, fs, path::Path};

type Fallible<T> = Result<T, Box<dyn core::error::Error>>;

fn compact(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

fn signatures(root: &Path) -> Fallible<BTreeMap<String, String>> {
    let mut out = BTreeMap::new();
    for entry in fs::read_dir(root.join("src"))? {
        let path = entry?.path();
        if path.extension().is_none_or(|s| s != "rs") {
            continue;
        }
        let module = path.file_stem().ok_or("no module")?.to_string_lossy();
        // The uncertain forms are new items, not plain functions: they are pinned by
        // tests/uncertain_u.rs.
        if module == "uncertain" {
            continue;
        }
        let source = fs::read_to_string(&path)?;
        // Float's required methods are public through its sealed public trait.
        let public = if module == "float" {
            source
                .split("impl Float")
                .next()
                .ok_or("no trait source")?
                .to_string()
        } else {
            source.clone()
        };
        for (prefix, text) in [("pub fn ", source.as_str()), ("    fn ", public.as_str())] {
            if prefix == "    fn " && module != "float" {
                continue;
            }
            for rest in text.split(prefix).skip(1) {
                let end = rest
                    .find(if prefix == "pub fn " { '{' } else { ';' })
                    .ok_or("unterminated signature")?;
                let declaration = rest.get(..end).ok_or("bad signature")?;
                let name = declaration.split(['<', '(']).next().ok_or("no name")?;
                // Uncertain forms written by hand are pinned by tests/uncertain_u.rs.
                if name.starts_with('$') || name.ends_with("_u") || name.ends_with("_propagate") {
                    continue;
                }
                out.insert(
                    format!("rust|{module}::{name}"),
                    compact(&format!("fn {declaration}")),
                );
            }
        }
    }
    let header = fs::read_to_string(root.join("capi/include/ricemath_viewfactor.h"))?;
    for line in header
        .lines()
        .filter(|s| s.contains("rm_viewfactor_") && s.ends_with(");"))
    {
        let start = line.find("rm_viewfactor_").ok_or("no C name")?;
        let name = line
            .get(start..)
            .ok_or("bad C name")?
            .split('(')
            .next()
            .ok_or("no C name")?;
        out.insert(format!("c|{name}"), compact(line));
    }
    Ok(out)
}

fn check_pins(data: &str, current: &BTreeMap<String, String>) -> Fallible<()> {
    let mut pins = 0;
    for line in data
        .lines()
        .filter(|s| s.starts_with("rust|") || s.starts_with("c|"))
    {
        let (key, signature) = line.rsplit_once('|').ok_or("bad signature pin")?;
        if current.get(key).map(String::as_str) != Some(signature) {
            return Err(format!("{key}: pinned signature changed or missing").into());
        }
        pins += 1;
    }
    if pins == 0 {
        return Err("no signature pins".into());
    }
    Ok(())
}

#[test]
fn plain_signatures_and_result_bits() -> Fallible<()> {
    // Given pinned calls, when replayed, then signatures and both result types stay unchanged.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let data = fs::read_to_string(root.join("tests/data/plain_api.txt"))?;
    check_pins(&data, &signatures(root)?)?;
    replay_bits(&data)
}

#[test]
fn signature_checker_rejects_changes_and_removal() -> Fallible<()> {
    let current = BTreeMap::from([("rust|example::plain".into(), "fnplain(x:f64)->f64".into())]);
    let pin = "rust|example::plain|fnplain(x:f64)->f64";
    check_pins(pin, &current)?;
    for changed in [
        BTreeMap::new(),
        BTreeMap::from([("rust|example::plain".into(), "fnplain(x:f32)->f32".into())]),
    ] {
        let err = check_pins(pin, &changed)
            .err()
            .ok_or("accepted changed signature")?;
        assert!(err.to_string().contains("example::plain"));
    }
    Ok(())
}

#[test]
fn scope_covers_public_functions() -> Fallible<()> {
    // Given the scope document, when compared to src, then every function has a decision.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let doc = fs::read_to_string(root.join("docs/uncertainty-scope.md"))?;
    for name in signatures(root)?
        .keys()
        .filter_map(|s| s.strip_prefix("rust|"))
    {
        let row = doc
            .lines()
            .find(|line| line.starts_with(&format!("| `{name}` |")))
            .ok_or_else(|| format!("{name}: missing uncertainty scope row"))?;
        assert!(
            row.contains("| in scope |") || row.contains("| not in scope:"),
            "{name}: no decision"
        );
    }
    Ok(())
}

fn replay_bits(data: &str) -> Fallible<()> {
    let mut count = BTreeMap::<(&str, &str), usize>::new();
    for line in data.lines().filter(|s| s.starts_with("bits|")) {
        let mut fields = line.split('|').skip(1);
        let name = fields.next().ok_or("missing function")?;
        let kind = fields.next().ok_or("missing type")?;
        let inputs = fields.next().ok_or("missing inputs")?;
        let expected = fields.next().ok_or("missing result")?;
        let values: Vec<f64> = inputs
            .split(',')
            .map(str::parse)
            .collect::<Result<_, _>>()?;
        let mut args = [0.0; 9];
        for (slot, value) in args.iter_mut().zip(&values) {
            *slot = *value;
        }
        let shields = inputs
            .split(',')
            .nth(3)
            .unwrap_or("0")
            .parse::<u32>()
            .unwrap_or(0);
        let actual = match kind {
            "f64" => format!(
                "{:016x}",
                call(name, args, shields)
                    .map_err(|e| format!("{name}: {e}"))?
                    .to_bits()
            ),
            "f32" => format!(
                "{:08x}",
                call(name, args.map(f32::from_f64), shields)
                    .map_err(|e| format!("{name}: {e}"))?
                    .to_bits()
            ),
            _ => return Err(format!("{name}: unknown type {kind}").into()),
        };
        if actual != expected {
            return Err(
                format!("{name} {kind} ({inputs}): bits {actual}, pinned {expected}").into(),
            );
        }
        *count.entry((name, kind)).or_default() += 1;
    }
    if count.is_empty() {
        return Err("no result pins".into());
    }
    for line in data.lines().filter(|s| s.starts_with("rust|")) {
        let mut parts = line.split('|').skip(1);
        let name = parts.next().ok_or("no pinned function")?;
        let signature = parts.next().ok_or("no pinned signature")?;
        if signature.ends_with("->Result<T,Error>") {
            for kind in ["f64", "f32"] {
                if count.get(&(name, kind)).copied().unwrap_or(0) < 3 {
                    return Err(format!("{name} {kind}: fewer than three result points").into());
                }
            }
        }
    }
    Ok(())
}

#[test]
fn result_checker_names_changed_function() -> Fallible<()> {
    let data = fs::read_to_string("tests/data/plain_api.txt")?;
    let line = data
        .lines()
        .find(|s| s.starts_with("bits|"))
        .ok_or("no result pins")?;
    let (prefix, _) = line.rsplit_once('|').ok_or("no bits")?;
    let err = replay_bits(&format!("{prefix}|invalid"))
        .err()
        .ok_or("accepted wrong bits")?;
    let name = line.split('|').nth(1).ok_or("no name")?;
    assert!(err.to_string().contains(name));
    Ok(())
}

include!("data/plain_dispatch.rs");

#[test]
fn missing_result_pins_name_function() -> Fallible<()> {
    let data = fs::read_to_string("tests/data/plain_api.txt")?;
    let prefix = "bits|rectangle_pairs::parallel_rectangles|f32|";
    let missing = data
        .lines()
        .filter(|s| !s.starts_with(prefix))
        .collect::<Vec<_>>()
        .join("\n");
    let err = replay_bits(&missing)
        .err()
        .ok_or("accepted missing results")?;
    assert!(
        err.to_string()
            .contains("rectangle_pairs::parallel_rectangles")
    );
    Ok(())
}

#[test]
fn libm_version_is_exact() -> Fallible<()> {
    // Given the manifest, when read, then libm has the exact version of all ricemath libraries.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let text = fs::read_to_string(root.join("Cargo.toml"))?;
    let line = text
        .lines()
        .find(|line| line.starts_with("libm"))
        .ok_or("no libm line")?;
    assert!(line.contains("\"=0.2.16\""), "libm is not pinned: {line}");
    assert!(!line.contains("force-soft-floats"), "force-soft-floats set");
    Ok(())
}
