## Edge, property and name tests, exact libm version (unreleased)

The version of libm is exact: `=0.2.16`, as in all ricemath libraries. New tests: `tests/edge_inputs.rs` (NaN, infinity, -0.0, subnormal and largest numbers in each argument of each plain function: an error or a value, never a panic or a NaN), `tests/properties.rs` (laws with a fixed seed) and `tests/api_names.rs` (each plain function has a pin and an edge test). The edge test found no fault: no input that gave NaN or a panic needed a change in `src/`.
