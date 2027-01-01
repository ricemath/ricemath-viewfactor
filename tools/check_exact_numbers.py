# Exact numbers use integer fractions; cited marks measurements, exact-ok marks limits or tables.
"""Check decimal Rust literals with exact rational arithmetic, without third-party modules."""


def check_text(_where: str, _text: str) -> list[str]:
    """Return diagnostics for decimal literals that need a fraction or a mark."""
    return []


def self_test() -> None:
    """Exercise the required rejection before the checker exists."""
    errors = check_text("case.rs", "0.3333333333333333")
    if errors != [
        "case.rs:1: literal 0.3333333333333333 is not exact; use a fraction or mark"
    ]:
        raise AssertionError(errors)


if __name__ == "__main__":
    self_test()
