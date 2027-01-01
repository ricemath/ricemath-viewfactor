# Exact numbers in Rust

An exact number contains no measurement: an integer, a fraction of integers in a
formula, a number defined by a standard, or a mathematical constant. Round it to
the float type once only. This rule follows the owner's decision of 2026-12-24.

The arithmetic rule has seven parts:

a. Write a fraction as two integers and one division in the float type:
   `1.0 / 3.0`, never `0.3333333333333333`.
b. Combine exact factors before rounding: `(2/3) * (9/4)` becomes `3/2`.
c. Use the fewest roundings: for `1/q`, divide by the integer (`x / 3.0`);
   otherwise multiply by one constant.
d. Use a product or `powi` for an integer exponent, `sqrt` for `1/2`, and
   `cbrt` for `1/3`. For another fixed `p/q`, use `pow` with one constant.
e. Use `core::f64::consts` or `core::f32::consts` for a mathematical constant.
   Otherwise use one constant with 17 significant digits and its exact formula
   in a comment. A number defined by a standard has all its digits.
f. Write a power of ten as `1eN`, with `N` zero or positive. For a negative
   power, divide (`x / 1e7`).
g. A measured, fitted, or chosen number is not exact. Write it as its source
   prints it and mark it `cited`.

## Check and marks

Run `python3 -I tools/check_exact_numbers.py --self-test` for the in-memory
regression cases and `python3 -I tools/check_exact_numbers.py` for the scope.
The gate fragment runs both commands in that order. The checker uses exact
rational arithmetic to test decimal values; it does not convert them to floats.

A decimal literal passes without a mark if its value is an integer or its
reduced denominator is a power of two. Thus `0.125` passes and `0.1` fails.
Integer literals, tuple indices, ranges, and integer method calls are not
checked as decimal literals. Comments, strings, raw strings, and character
literals are ignored; lifetimes remain code. Nested block comments are handled.
Checking ends at a code line whose stripped text is `#[cfg(test)]`.

The marks must start the text of an actual `//` comment, after whitespace:

- `// cited: <source>` permits measured, fitted, or chosen values on that line.
  The source identifies the citation in the function's documentation.
- `// cited-begin: <source>` and `// cited-end` permit such values in a block.
- `// exact-ok: <reason>` permits a tolerance or an algorithm limit on that
  line. It must never excuse a number in a formula.
- `// exact-ok-begin: <reason>` and `// exact-ok-end` permit only a table of
  mathematical constants under part e. Give the exact formula or generator
  in the reason.

A starting mark with no text after its colon is an error. A mark embedded in
another comment, such as `// note: cited: x`, gives no exemption. The checker
validates the syntax of marks; reviewers must verify their sources and uses.
It detects decimal literals, not algebraic simplification, exponent choices,
or the provenance of a constant.

## Initial scope and deferred files

`tools/exact_scope.txt` contains 19 tracked, hand-written Rust source files,
sorted by path. Every listed file passes without changing library arithmetic.
Files in `src/generated/` are generated and remain outside the scope. There
are no other generated files among the tracked Rust sources examined here.

These hand-written source files remain outside the scope for later work:

| File | Refused decimal literals |
| --- | ---: |
| `src/polygon.rs` | 12 |
| `src/uncertain.rs` | 3 |

The 15 refused literals are recorded as exclusions, not corrected by this
change. A task that adds a source file with new functions adds its path to the
scope. A missing scoped file causes the check to fail.

The generated source files are also excluded, regardless of whether they pass.
A diagnostic scan found zero refused literals in each:

| Generated file | Refused decimal literals |
| --- | ---: |
| `src/generated/cones.rs` | 0 |
| `src/generated/cylinder_enclosure.rs` | 0 |
| `src/generated/disk_pairs.rs` | 0 |
| `src/generated/element_views.rs` | 0 |
| `src/generated/offset_rectangles.rs` | 0 |
| `src/generated/rectangle_pairs.rs` | 0 |
| `src/generated/relations.rs` | 0 |
| `src/generated/sphere_views.rs` | 0 |
| `src/generated/strips_2d.rs` | 0 |
| `src/generated/tubes_2d.rs` | 0 |
