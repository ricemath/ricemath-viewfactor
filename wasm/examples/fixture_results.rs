//! Native results of every fixture row for replay under `WebAssembly` or C bindings.
//! Pass `--c-abi` to encode C argument positions; the default encodes flattened wasm inputs.
//!
//! Line: `R`, type (`f64` or `f32`), function number, case (file and row), arguments, results,
//! status, detail field or `-`; the lists are comma separated 16-digit hex of `to_bits`
//! (`-` for an empty list). The last line is `END <count>`. A `BadCall`, a row without an error
//! that gives an error, or a row with an error that does not give it: text on stderr, exit 1.
use core::fmt::Write as _;
use ricemath_viewfactor::Error;
use ricemath_viewfactor_capi::{RmViewfactorErrorDetail, error_code};
use ricemath_viewfactor_wasm::{FUNCTION_NAMES, Fault, call};
use std::io::Write as _;
use std::process::ExitCode;

// Both precisions of one fixture file under `tests/data/`.
macro_rules! data {
    ($($n:literal),*) => {[$(
        ($n, include_str!(concat!("../../tests/data/", $n, ".tsv"))),
        (concat!($n, "_f32"), include_str!(concat!("../../tests/data/", $n, "_f32.tsv"))),
    )*]};
}

const DATA: [(&str, &str); 18] = data!(
    "annulus_pairs",
    "coaxial_cylinders",
    "element_disk_offset",
    "element_offset",
    "gray_exchange",
    "gray_network",
    "perp_offset",
    "sphere_offset",
    "unequal_tubes"
);
const VALUES: [(&str, &str); 2] = [
    ("values", include_str!("../../tests/fixtures/values.tsv")),
    (
        "values_f32",
        include_str!("../../tests/fixtures/values_f32.tsv"),
    ),
];
// cones.tsv has value rows only: no error column and no separate f32 file.
const CONES: (&str, &str) = ("cones", include_str!("../../tests/fixtures/cones.tsv"));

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

// Encode the same core outcome using the C argument list instead of flattened wasm inputs.
// Result bits and detail text remain the native core reference in either mode.
fn c_status(number: u32, detail: &RmViewfactorErrorDetail) -> i32 {
    let inputs: &[&str] = match number {
        24 => &["r1", "r2", "z"],
        36 => &["r1", "r2"],
        40 => &[
            "n",
            "f",
            "f_len",
            "area",
            "area_len",
            "emissivity",
            "emissivity_len",
            "eb",
            "eb_len",
            "work",
            "work_len",
            "q",
            "q_len",
        ],
        43 => &["p0", "p1", "p2"],
        _ => return detail.code,
    };
    if detail.code & 255 != 1 {
        return detail.code;
    }
    let field: Vec<u8> = detail
        .field
        .iter()
        .take_while(|&&c| c != 0)
        .map(|c| c.to_ne_bytes()[0])
        .collect();
    let name = inputs
        .iter()
        .copied()
        .find(|name| name.as_bytes() == field)
        .unwrap_or("");
    error_code(&Error::InvalidInput { name, reason: "" }, inputs)
}

// One row: the line, or the text of the failure.
fn row(
    file: &str,
    line_no: usize,
    columns: &[&str],
    line: &str,
    c_abi: bool,
) -> Result<Option<String>, String> {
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
    // A fixture with no error column (cones.tsv) is a value row.
    let error = columns
        .iter()
        .position(|c| *c == "error")
        .and_then(|i| fields.get(i).copied())
        .unwrap_or("-");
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
                if c_abi {
                    c_status(number, &f.detail())
                } else {
                    f.detail().code
                },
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

fn run(c_abi: bool) -> Result<Vec<String>, String> {
    let mut lines = Vec::new();
    for (file, text) in VALUES.into_iter().chain(DATA).chain([CONES]) {
        let mut rows = text
            .lines()
            .enumerate()
            .filter(|(_, l)| !l.starts_with('#'));
        let (_, header) = rows
            .next()
            .ok_or_else(|| format!("{file}: no column line"))?;
        let columns: Vec<&str> = header.split('\t').collect();
        for (i, line) in rows {
            lines.extend(row(file, i + 1, &columns, line, c_abi)?);
        }
    }
    Ok(lines)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if !args.is_empty() && args != ["--c-abi"] {
        let _ = writeln!(std::io::stderr(), "usage: fixture_results [--c-abi]");
        return ExitCode::FAILURE;
    }
    match run(!args.is_empty()) {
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

#[cfg(test)]
mod tests {
    use super::c_status;
    use ricemath_viewfactor::Error;
    use ricemath_viewfactor_capi::fault_of;

    #[test]
    fn c_abi_positions_follow_pointer_and_length_arguments() {
        for (number, name, expected) in [
            (24, "r1", 257),
            (24, "r2", 513),
            (24, "z", 769),
            (36, "r2", 513),
            (40, "area", 1025),
            (40, "emissivity", 1537),
            (40, "eb", 2049),
            (43, "p1", 513),
            (43, "p2", 769),
        ] {
            let detail = fault_of(&Error::InvalidInput { name, reason: "" }, &[]).detail();
            assert_eq!(c_status(number, &detail), expected);
            assert_eq!(detail.code, 1);
        }
        let detail = fault_of(&Error::NoValue { reason: "" }, &[]).detail();
        assert_eq!(c_status(24, &detail), 2);
        let detail = fault_of(
            &Error::InvalidInput {
                name: "r2",
                reason: "",
            },
            &["r1", "r2"],
        )
        .detail();
        assert_eq!(c_status(3, &detail), 513);
    }
}
