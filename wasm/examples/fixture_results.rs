//! Native results of every fixture row, one `R` line per row, for the replay under `WebAssembly`.
//!
//! Line: `R`, type (`f64` or `f32`), function number, case (file and row), arguments, results,
//! status, detail field or `-`; the lists are comma separated 16-digit hex of `to_bits`
//! (`-` for an empty list). The last line is `END <count>`. A `BadCall`, a row without an error
//! that gives an error, or a row with an error that does not give it: text on stderr, exit 1.
use core::fmt::Write as _;
use ricemath_viewfactor_wasm::{FUNCTION_NAMES, Fault, call};
use std::io::Write as _;
use std::process::ExitCode;

const FILES: [(&str, &str); 20] = [
    ("values", include_str!("../../tests/fixtures/values.tsv")),
    (
        "values_f32",
        include_str!("../../tests/fixtures/values_f32.tsv"),
    ),
    (
        "annulus_pairs",
        include_str!("../../tests/data/annulus_pairs.tsv"),
    ),
    (
        "annulus_pairs_f32",
        include_str!("../../tests/data/annulus_pairs_f32.tsv"),
    ),
    (
        "coaxial_cylinders",
        include_str!("../../tests/data/coaxial_cylinders.tsv"),
    ),
    (
        "coaxial_cylinders_f32",
        include_str!("../../tests/data/coaxial_cylinders_f32.tsv"),
    ),
    (
        "element_disk_offset",
        include_str!("../../tests/data/element_disk_offset.tsv"),
    ),
    (
        "element_disk_offset_f32",
        include_str!("../../tests/data/element_disk_offset_f32.tsv"),
    ),
    (
        "element_offset",
        include_str!("../../tests/data/element_offset.tsv"),
    ),
    (
        "element_offset_f32",
        include_str!("../../tests/data/element_offset_f32.tsv"),
    ),
    (
        "gray_exchange",
        include_str!("../../tests/data/gray_exchange.tsv"),
    ),
    (
        "gray_exchange_f32",
        include_str!("../../tests/data/gray_exchange_f32.tsv"),
    ),
    (
        "gray_network",
        include_str!("../../tests/data/gray_network.tsv"),
    ),
    (
        "gray_network_f32",
        include_str!("../../tests/data/gray_network_f32.tsv"),
    ),
    (
        "perp_offset",
        include_str!("../../tests/data/perp_offset.tsv"),
    ),
    (
        "perp_offset_f32",
        include_str!("../../tests/data/perp_offset_f32.tsv"),
    ),
    (
        "sphere_offset",
        include_str!("../../tests/data/sphere_offset.tsv"),
    ),
    (
        "sphere_offset_f32",
        include_str!("../../tests/data/sphere_offset_f32.tsv"),
    ),
    (
        "unequal_tubes",
        include_str!("../../tests/data/unequal_tubes.tsv"),
    ),
    (
        "unequal_tubes_f32",
        include_str!("../../tests/data/unequal_tubes_f32.tsv"),
    ),
];

/// Columns that hold no argument.
const NOT_ARGS: [&str; 9] = [
    "function", "error", "o", "o_dec", "scale", "k", "x", "work", "q",
];

fn hex(list: &[f64]) -> String {
    if list.is_empty() {
        return "-".to_string();
    }
    let mut text = String::new();
    for (i, v) in list.iter().enumerate() {
        let _ = write!(
            text,
            "{}{:016x}",
            if i == 0 { "" } else { "," },
            v.to_bits()
        );
    }
    text
}

// The text of the detail field of a core error.
fn field_of(f: &ricemath_viewfactor_capi::Fault) -> String {
    f.detail()
        .field
        .iter()
        .take_while(|&&c| c != 0)
        .map(|&c| char::from(c.to_ne_bytes()[0]))
        .collect()
}

// One row: the line, or the text of the failure.
fn row(file: &str, line_no: usize, columns: &[&str], line: &str) -> Result<Option<String>, String> {
    let at = format!("{file}:{line_no}");
    let fields: Vec<&str> = line.split('\t').collect();
    if fields.len() != columns.len() {
        return Err(format!("{at}: wrong field count"));
    }
    let get = |name: &str| {
        columns
            .iter()
            .position(|c| *c == name)
            .and_then(|i| fields.get(i).copied())
            .ok_or_else(|| format!("{at}: no column {name}"))
    };
    let name = get("function")?;
    let number = FUNCTION_NAMES
        .iter()
        .position(|n| n.to_str() == Ok(name))
        .ok_or_else(|| format!("{at}: unknown function {name}"))?;
    let mut args = Vec::new();
    for (c, f) in columns.iter().zip(&fields) {
        if NOT_ARGS.contains(c) || *f == "-" {
            continue;
        }
        for item in f.split(',').filter(|s| !s.is_empty()) {
            args.push(
                item.parse::<f64>()
                    .map_err(|e| format!("{at}: {item}: {e}"))?,
            );
        }
    }
    // These files have a trailing placeholder column after the last argument of the function.
    match name {
        "annulus_to_coaxial_disk" => args.truncate(4),
        "element_to_parallel_disk_offset" => args.truncate(3),
        _ => {}
    }
    let number = u32::try_from(number).map_err(|e| format!("{at}: {e}"))?;
    let mut out = Vec::new();
    let single = file.ends_with("_f32");
    let outcome = if single {
        call::<f32>(number, &args, &mut out)
    } else {
        call::<f64>(number, &args, &mut out)
    };
    let error = get("error")?;
    let (status, detail) = match (&outcome, error) {
        (Ok(()), "-") => (0, "-".to_string()),
        (Err(Fault::Core(f)), e) if e != "-" => {
            let (kind, field) = (f.detail().code & 255, field_of(f));
            let ok = match e.strip_prefix("InvalidInput:") {
                Some(want) => kind == 1 && field == want,
                None => e == "NoValue" && kind == 2,
            };
            if !ok {
                return Err(format!("{at}: expected {e}, got code {}", f.detail().code));
            }
            (
                f.detail().code,
                if field.is_empty() { "-".into() } else { field },
            )
        }
        // The module has one list for the whole enclosure: it cannot hold a row whose sizes
        // disagree (the core refuses those with an error row, the module refuses the list).
        (Err(Fault::BadCall(_)), e) if e != "-" && name == "gray_enclosure_heat_flows" => {
            return Ok(None);
        }
        // The module owns the work and result buffers: a row about their sizes has no call.
        (Ok(()), "InvalidInput:work" | "InvalidInput:q") => return Ok(None),
        (Err(Fault::BadCall(why)), _) => return Err(format!("{at}: BadCall: {why}")),
        _ => return Err(format!("{at}: expected {error:?}, got {outcome:?}")),
    };
    Ok(Some(format!(
        "R\t{}\t{number}\t{at}\t{}\t{}\t{status}\t{detail}",
        if single { "f32" } else { "f64" },
        hex(&args),
        hex(&out)
    )))
}

fn run() -> Result<Vec<String>, String> {
    let mut lines = Vec::new();
    for (file, text) in FILES {
        let mut rows = text
            .lines()
            .enumerate()
            .filter(|(_, l)| !l.starts_with('#'));
        let (_, header) = rows
            .next()
            .ok_or_else(|| format!("{file}: no column line"))?;
        let columns: Vec<&str> = header.split('\t').collect();
        for (i, line) in rows {
            lines.extend(row(file, i + 1, &columns, line)?);
        }
    }
    Ok(lines)
}

fn main() -> ExitCode {
    match run() {
        Ok(lines) => {
            let mut out = std::io::stdout().lock();
            let done = lines
                .iter()
                .try_for_each(|l| writeln!(out, "{l}"))
                .and_then(|()| writeln!(out, "END {}", lines.len()));
            if done.is_ok() {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Err(text) => {
            let _ = writeln!(std::io::stderr(), "fixture_results: {text}");
            ExitCode::FAILURE
        }
    }
}
