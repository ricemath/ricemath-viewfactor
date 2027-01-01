# Exact numbers use integer fractions; cited marks measurements, exact-ok marks limits or tables.
"""Check decimal Rust literals with exact rational arithmetic, without third-party modules."""

import argparse
import re
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TOKEN = re.compile(
    r"(?P<line>//[^\n]*)|(?P<block>/\*)"
    r'|(?P<raw>(?:br|cr|r)(?P<hashes>\#*)")'
    r'|(?P<string>(?:b|c)?"(?:\\[\s\S]|[^"\\])*")'
    r"|(?P<char>b?'(?:\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|[\s\S])|[^'\\\n])')"
    r"|(?P<word>[a-zA-Z_][a-zA-Z_0-9]*)"
    r"|(?P<other>[\s\S])"
)
NUMBER = re.compile(
    r"(?P<word>[a-zA-Z_][a-zA-Z_0-9]*)"
    r"|(?P<base>0[xob][a-zA-Z_0-9]*)"
    r"|(?P<number>[0-9][0-9_]*(?:\.(?![.a-zA-Z_])[0-9_]*)?"
    r"(?:[eE][+-]?[0-9_]+)?(?:f32|f64|[iu](?:8|16|32|64|128|size))?)"
)
MARK = re.compile(r"^(cited(?:-begin)?|exact-ok(?:-begin)?):\s*(.*)$")


def block_end(text: str, start: int) -> int:
    """Find the end of a Rust block comment, including nested comments."""
    depth = 1
    for match in re.finditer(r"/\*|\*/", text[start:]):
        depth += 1 if match[0] == "/*" else -1
        if depth == 0:
            return start + match.end()
    return len(text)


def token_end(text: str, match: re.Match[str]) -> int:
    """Return a token's end, extending raw strings and nested block comments."""
    if match.lastgroup == "block":
        return block_end(text, match.end())
    if match.group("raw") is not None:
        close = '"' + match["hashes"]
        end = text.find(close, match.end())
        return len(text) if end < 0 else end + len(close)
    return match.end()


def code_and_comments(text: str) -> tuple[str, dict[int, str]]:
    """Mask non-code while preserving positions and collect actual line comments."""
    code = list(text)
    comments: dict[int, str] = {}
    pos = 0
    line = 1
    while pos < len(text):
        match = TOKEN.match(text, pos)
        assert match is not None
        end = token_end(text, match)
        if match.lastgroup == "line":
            comments[line] = match[0][2:].strip()
        if match.lastgroup not in {"word", "other"}:
            code[pos:end] = ["\n" if char == "\n" else " " for char in text[pos:end]]
        line += text.count("\n", pos, end)
        pos = end
    return "".join(code), comments


def decimal_literals(code: str) -> list[str]:
    """Return decimal number tokens, excluding bases, integers and tuple indices."""
    literals = []
    for match in NUMBER.finditer(code):
        if match.lastgroup != "number":
            continue
        literal = match[0]
        if re.search(r"[iu](?:8|16|32|64|128|size)$", literal):
            continue
        prefix = code[: match.start()].rstrip()
        if prefix.endswith(".") and not prefix.endswith(".."):
            continue
        if "." in literal or "e" in literal.lower() or literal.endswith(("f32", "f64")):
            literals.append(literal)
    return literals


def is_exact(literal: str) -> bool:
    """Test whether a decimal value has a power-of-two denominator."""
    value = re.sub(r"f(?:32|64)$", "", literal).replace("_", "")
    denominator = Fraction(value).denominator
    return denominator & (denominator - 1) == 0


def update_marks(comment: str, active: set[str]) -> tuple[bool, str | None]:
    """Apply block marks and validate that a starting mark has a reason."""
    if comment in {"cited-end", "exact-ok-end"}:
        active.discard(comment.removesuffix("-end"))
    match = MARK.fullmatch(comment)
    if match is None:
        return bool(active), None
    name, reason = match.groups()
    if not reason.strip():
        return bool(active), f"mark {name}: needs text after the colon"
    if name.endswith("-begin"):
        active.add(name.removesuffix("-begin"))
    return True, None


def check_text(where: str, text: str) -> list[str]:
    """Return diagnostics for decimal literals that need a fraction or a mark."""
    code, comments = code_and_comments(text)
    errors = []
    active: set[str] = set()
    for line, source in enumerate(code.splitlines(), 1):
        if source.strip() == "#[cfg(test)]":
            break
        marked, error = update_marks(comments.get(line, ""), active)
        if error is not None:
            errors.append(f"{where}:{line}: {error}")
        if not marked:
            errors.extend(
                f"{where}:{line}: literal {literal} is not exact; use a fraction or mark"
                for literal in decimal_literals(source)
                if not is_exact(literal)
            )
    return errors


def passing_cases() -> tuple[str, ...]:
    """List required passing forms and lexical edge cases."""
    return (
        "1.0 / 3.0",
        "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
        "0.1; // cited: Smith 1990",
        "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
        "1e-18; // exact-ok: stop limit",
        "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
        "7 + 0xFF + 0b1 + 0o7 + 1_000",
        "pair.0 + pair.1.0; 1..2; 1.max(2); 3u8",
        '"0.1"; // 0.1',
        "/* 0.1 /* nested 0.1 */ 0.1 */",
        'r#"0.3"#',
        "3f64 + 2_f32 + 1_000.5",
        "#[cfg(test)]\n0.3",
        "fn f<'a>(x: &'a f64) {}",
        "'x'; '\\n'; '\\u{31}'; b'x'; 0.5",
        'br##"0.3 \\" #"##; c"0.1";',
        "/* #[cfg(test)] */\n0.5",
        '"// cited-begin: forged"; 0.5',
        "1.; 1.e3; 1..=2; 0xff_u32; 7usize",
    )


def failing_cases() -> tuple[str, ...]:
    """List required failures and cases that must not bypass checking."""
    return (
        "0.3333333333333333",
        "0.1_f64",
        "0.1f32",
        "1e-7",
        "2.5e-3",
        "3.1_41",
        "1_000.1",
        "1.1e0",
        "0.1; // cited:",
        "0.1; // exact-ok:",
        "// cited-begin:",
        "// cited-begin: source\n0.1\n// cited-end\n0.1",
        "0.1; // note: cited: x",
        "// exact-ok-begin:",
        "// exact-ok-begin: table formula\n0.1\n// exact-ok-end\n0.1",
        '"#[cfg(test)]";\n0.1',
        "/* // cited-begin: forged */ 0.1",
        'r#"// cited: forged"#; 0.1',
        "fn f<'a>() { let x = 0.1; }",
    )


def self_test() -> None:
    """Check every required form in memory and the exact diagnostic format."""
    for text in passing_cases():
        assert not check_text("case.rs", text), (text, check_text("case.rs", text))
    for text in failing_cases():
        assert check_text("case.rs", text), text
    assert check_text("case.rs", "\n0.3333333333333333") == [
        "case.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    ]
    assert check_text("case.rs", "1.0 / 3.0") == []
    print("check_exact_numbers self-test: ok")


def check_scope(root: Path) -> list[str]:
    """Read each scoped file relative to the repository and report missing files."""
    errors = []
    for entry in (root / "tools/exact_scope.txt").read_text(encoding="utf-8").splitlines():
        if not entry.strip():
            continue
        path = root / entry
        if not path.is_file():
            errors.append(f"{entry}: not a file")
        else:
            errors.extend(check_text(entry, path.read_text(encoding="utf-8")))
    return errors


def main() -> int:
    """Run the in-memory tests or check the repository scope."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        self_test()
        return 0
    try:
        errors = check_scope(ROOT)
    except OSError as error:
        print(f"check_exact_numbers: {error}")
        return 1
    if errors:
        print("\n".join(errors))
        return 1
    print("check_exact_numbers: ok")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
