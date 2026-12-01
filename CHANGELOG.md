# Changelog

## Unreleased

- Repository seeded (gate, rules, licences, lint standard v1).
- Shared API: the sealed `Float` trait (f32, f64, libm) and `Error` with the input checks.
- `reciprocity`, `summation_remainder`, `parallel_rectangles` and `perpendicular_rectangles`, with
  tests and the replay of every fixture row (f64 and f32).
- Stub modules and specs for the other 22 functions; fixtures for all 26 functions with an mpmath
  oracle, a second mpmath route (numerical integrals of the definitions) and scipy quadrature;
  fixture, spec and lint checks in the gate.
