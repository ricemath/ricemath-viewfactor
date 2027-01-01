SVERIF verification report, 2026-12-06, base 6cc670c5544cdb01b77e38c3047bdc8016c4b889.

The 2027-01-01 independent recheck below is the current verdict. Earlier dated entries are history; their environment failures and repair claims are not current evidence. Grade B remains a limited verification result for the historical 45-function checklist. Grouped cells enumerate every checklist id; yes applies to the stated evidence, and SKIPPED never means yes.

| Statement ids in docs/sverif/dod.md | Result | Evidence |
| --- | --- | --- |
| D1.1–D1.22 | yes | All 18 historical spec test targets compile and pass; current spec checker: 19 specs, 46 implemented functions. The route matrix below retains the historical 45-function boundary. |
| D1.23 | SKIPPED (limit, B) | F1a: no authorized upstream view-factor API snapshot in docs/sources/; numerical-package documentation is not that inventory. |
| D1.24 | yes | Original release exclusions remain distinct from later additions in the release checklist and binding guides; documentation regressions pass. |
| D1.25 | yes, with owner exception | The approved num_core dependency accompanies libm (AGENTS.md §1.4); no_std checks below pass. Historical “libm only” wording predates this exception. |
| D2.1–D2.20 | yes | Fresh generation reproduced all 438 reference rows exactly, excluding the dated header. fresh_points_f64/f32 and freshness/count tests pass; O and available X are checked with generated component scales and mirror-derived k. |
| D3.1–D3.19 | yes | All 12 tests in tests/sverif.rs pass, including nonfinite arguments, first-invalid order, range endpoints, extreme values, network sizes/singularities, relation clamps and common scales. |
| D4.1–D4.6 | yes | Named route-matrix property tests pass in relations, rectangle_pairs, disk_pairs, cylinder_enclosure, sphere_views and strips_2d. |
| D4.7 | no (partial, B) | F1b: touching_cylinders, touching_tubes, symmetric_strip and O/X replays pass; independent reverse-emitter reciprocity is absent. Splitting and forward-source integration do not prove the whole statement. |
| D4.8–D4.17 | yes | All corresponding module targets and named route-matrix properties pass, including annular splitting, finite-cylinder reciprocity, offset tiles, triangle splits and gray exchange. |
| D4.18–D4.20 | yes | gray_network generated_f64/f32 and sverif network_sizes_row_bounds_singular_and_conservation/common_length_scale_keeps_factors pass. |
| D5.1–D5.3 | yes | C replay target: 4 passed, including replay_later_functions_both_types and later_null_and_mutation_both_types. Earlier smoke/thread evidence is retained. |
| D5.4–D5.13 | yes (retained evidence) | Existing C/Node/Python/Go binding verification above the repair audit remains historical evidence. This recheck reruns Go documentation and WebAssembly uncertainty tests; it does not claim a new complete binding campaign. |
| D6.1, D6.2 | yes for historical inventory | Public-item and binding-contract audit below checked against current docs; public_numeric_helpers_document_units_domains_and_basis, function-doc checks and doctests pass. |
| D6.3 | SKIPPED (source limit, B) | F1c: honest API contracts and local derivations pass the bibliography checks, but four finite-cylinder forms and sphere_to_triangle retain unread sources and missing locators. No original-source verification is claimed. |
| D6.4 | no (partial, B) | F2/F3: VERSION, Float, Error and Rect examples pass; the universal item-to-example claim remains unproved. Float::MANTISSA_DIGITS has a declaration doc but no usage in the Float rustdoc example; no complete D1/D5 item-to-example map exists in the repair audit. |
| D6.5 | yes | Historical function docs retain their arithmetic policy, including finite-cylinder intermediate rounding. Helper doc regression and fresh f32 replays pass. |
| D6.6 | yes | Release checklist and binding guides distinguish original 26, historical 45 and later APIs, and disclaim unavailable upstream verification. Link and guide-ordering checks pass. |
| D7.1–D7.3 | yes | Manifest: 9 files match. Fresh generation uses repository mpmath/numpy/scipy oracles without calling Rust; all 438 type-rounded rows reproduce exactly. Header versions match the installed packages. |
| D7.4 | yes within tested coverage | Fresh O/X bounds and module replays pass; all 12 replay_guard tests pass, including deliberately incorrect values, missing validation and wrong error names. No fixture or tolerance changed. |
| D7.5 | yes (audit, with named limits) | Every one of the 19 matrix targets passes; every_spec_has_a_route_and_property_audit passes. Missing X and reverse-strip reciprocity remain explicit limitations, not successful comparisons. |
| D7.6, D7.7 | yes | Verification and rejection-guard tests pass without ignored tests. Each focused target finishes below one minute. This row adds no test, database operation, Petri change or logfile dependency. |
| D7.8 | SKIPPED (factory validation pending, B) | F4: the session explicitly forbids the whole gate. Earlier GATE GREEN belongs to an earlier recheck; no current-head gate result is claimed. |

Historical findings and rechecks (superseded by the current table and final dispositions):

F1 (B): all SKIPPED statements above form one finding. Missing local packages: mpmath and scipy (`python3 -I tools/sverif/fresh_points.py` -> `ModuleNotFoundError: No module named 'mpmath'`). Local wheel inventory contains pip/setuptools only; no network was attempted because this session prohibits it. Preserve existing generated data. Upstream implementation validation is also unavailable under provenance permissions; --upstream-src now rejects unsupported use. cargo public-api is absent, so src/lib.rs pub use declarations and spec checks provide the API inventory. Coverage SKIPPED: cargo-llvm-cov 0.9.1 is installed, but llvm-tools-preview is absent; its automatic component installation failed with a read-only filesystem error. No coverage result is claimed; coverage cannot establish correctness.

F1 binding coverage detail: C smoke calls all 45, but capi/tests/replay.rs does not replay values or InvalidInput/NoValue rows for annulus_to_coaxial_disk, annulus_to_coaxial_annulus, coaxial_cylinders_outer_to_inner, coaxial_cylinders_inner_to_outer, coaxial_cylinders_outer_to_self, coaxial_cylinders_outer_to_end, element_to_parallel_rectangle_offset, element_to_perpendicular_rectangle_offset, element_to_parallel_disk_offset, element_to_parallel_annulus_offset, perpendicular_rectangles_offset, two_surface_exchange, reradiating_exchange, shielded_plates_exchange, gray_enclosure_heat_flows, sphere_to_parallel_rectangle_offset, sphere_to_coaxial_annulus, sphere_to_triangle, parallel_cylinders_unequal. Go cgo exposes/replays the original 26 only; later names are outside its base surface. Python and wasm native replay cover all 45; wrapper PANIC/UNKNOWN_ERROR mappings do not constitute naturally triggered core error cases. These are test gaps, not proof of wrong results.

F2 (B): public type/constant examples and explicit f32 policy are missing (D6.4, D6.5). Evidence: VERSION's sole doc is “The crate version, from Cargo.toml”; Float's doc only describes the type and sealing. No implementation is changed by this row.

Retained far-field observation: rectangles (0,1,0,1), (30,31,30,31), z=1 give 9.820733206214228e-8 versus generated oracle 9.82073761236221e-8 (tools/oracle/formulas.py, 50 digits). The previous ignored test failed at its invented 1e-9 relative bound: `0 passed; 1 failed`. That is not a spec failure: the fixture header prescribes absolute corner-component scaling. The corrected active parallel_rectangles_offset_far_field_component_bound test passes that bound. No grade C/D/F finding is established, so no ignored failure is retained.

`cargo test --offline --locked -j 2 --test sverif`: 7 passed, 0 failed, 0 ignored. `cargo test --offline --locked -j 2 --test sverif -- --ignored`: exit 0, 0 tests, 7 filtered out (no ignored tests). Protected implementation, binding, spec, fixture and oracle paths are unchanged.


Post-check verification: the dynamically imported oracle returns `object | None`; Pyright reports 0 errors and Ruff reports all checks passed. All seven focused SVERIF tests pass. The prescribed gate rerun passes through XLL compilation and lint, then exits 1 at the Wine UDF harness because its runtime server directory is on a read-only filesystem. D7.8 remains SKIPPED; this run did not produce GATE GREEN.
SVERIF: B 2026-12-06 6cc670c5544cdb01b77e38c3047bdc8016c4b889

F3 (B) API documentation and arithmetic policy audit follow-up (D6.4, D6.5; rows VIEWF-SVERIF-FIX-2-API-DOCUMENTATION): this row's scope allows only tests/sverif.rs, docs/sverif/report.md and tools/gate.sh, so no src/ doc comment and no docs/ language guide was edited. D6.4 and D6.5 therefore stay `no`. Remaining gap, with the evidence from F2: `VERSION` in src/lib.rs has a one-line doc, `Float` in src/float.rs has no compilable usage example, and the original function docs (for example parallel_rectangles) do not state the D45 f32 arithmetic policy or reconcile intermediate rounding. Follow-through needed: a row whose allowed files include the src/ public doc comments, with a rustdoc example, domain, units and citation or API-contract basis per public item. No implementation change or dependency is needed for it.

F3 untested-function list, base binding replay: the 19 functions named in "F1 binding coverage detail" above have a C smoke call only; capi/tests/replay.rs has no value, InvalidInput or NoValue replay for them. Go cgo replays the original 26 only (later names are outside its base surface, not a defect). Python and wasm replay cover all 45. Error variants InvalidInput and NoValue for those 19 functions in the C replay are an explicit remaining gap; PANIC and UNKNOWN_ERROR wrapper mappings are not natural core error cases. Open binding work is a test gap, not a defect and not proof of wrong results. Nothing was numerically replayed for audit additions in this row, and no test was added or enabled.

F1 re-check (2026-12-07): `python3 -c "import mpmath"` still fails with `ModuleNotFoundError`; scipy is also absent (numpy only). No network is allowed in this session, so the fresh-point generator was not run, `tests/sverif/generated/fresh_points.tsv` is unchanged, and the SKIPPED statements D2.x, D3.x, D4.7 and D4.18 to D4.20 stay SKIPPED. Hand-typed oracle values are forbidden by AGENTS.md section 2.

Recheck 1 (2026-12-06): no test in tests/sverif.rs is ignored, so no ignore attribute was removed. `cargo test --offline --test sverif`: 7 passed, 0 failed, 0 ignored. No finding was closed.
F1 (B) still open: `python3 -I -c 'import mpmath'` fails with `ModuleNotFoundError`. The alternative interpreter named in the task was not run in this session (it needed an approval that was not given), so the generator was not run and tests/sverif/generated/fresh_points.tsv is unchanged. D2.x, D3.x, D4.7, D4.18 to D4.20, D7.4, D7.5 stay SKIPPED for this reason; no value was typed by hand. D1.23, D6.1 to D6.3, D6.6 stay SKIPPED as before; D7.8 stays SKIPPED because GATE GREEN was not observed in this row.
F2 and F3 (B) still open: `VERSION` in src/lib.rs still has a one-line doc and `Float` in src/float.rs has no usage example, because the merged fix row changed no src/ file. D6.4 and D6.5 stay no. The 19-function C replay gap is unchanged.
The lowest open grade is B; follow-up rows are in docs/sverif/followups.md.
SVERIF: B 2026-12-06 194c6a72f0cacfe5998a29675dd9a851a95e85e9

Public-doc example follow-up (VIEWF-SVERIF-FIX-R2-2-PUBLIC-DOC-EXAMPLES): added runnable VERSION and Float examples and the shared f32 arithmetic policy, with no implementation or dependency changes. Historical F2/F3 entries above describe earlier revisions; the table now records the closed Rust example gap and the remaining per-function policy gap separately. A scope clarification was requested before editing doc comments outside src/lib.rs and src/float.rs.

F3 update (row VIEWF-SVERIF-FIX-R2-3-CAPI-REPLAY-GAPS): the 19 functions listed in F1 binding coverage detail are now replayed in capi/tests/replay.rs (test replay_later_functions_both_types) over the generated rows of tests/data/*.tsv in both types: C bits equal the core bits, and the InvalidInput position codes, NoValue codes and error details equal the core and the fixture error column. Every function has at least one value row and one InvalidInput row. NoValue rows exist only where the fixture generator made them. The gap in F3 for these functions is closed. D5.1 to D5.3 stay SKIPPED: null-pointer and input-mutation sweeps for these 19 are not done, and no fresh oracle regeneration was possible (F1).

Recheck 2 (2026-12-06): no test in tests/sverif.rs is ignored, so no ignore attribute was removed. `cargo test --offline --test sverif`: 9 passed, 0 failed, 0 ignored (the fix row VIEWF-SVERIF-FIX-R2-1-ORACLE-FRESH-POINTS added the fresh-point and range-predicate tests). No finding with an ignored test exists.
F1 (B) still open: `python3 -I -c 'import mpmath'` fails with `ModuleNotFoundError`. The alternative interpreter named in the task needed an approval that was not given in this session, so tools/sverif/fresh_points.py was not run again and tests/sverif/generated/fresh_points.tsv is unchanged. The committed table is used by the passing tests, but this row did not regenerate it, so D2.x, D3.x, D4.7, D4.18 to D4.20, D7.4, D7.5 stay SKIPPED with this reason. D1.23, D6.1 to D6.3, D6.6 stay SKIPPED as before. D7.8 stays SKIPPED: GATE GREEN was not observed in this row.
F2 (B) partly closed: the VERSION and Float examples exist (D6.4 yes). D6.5 stays no: per-function f32 policy statements are not in the function docs.
F3 (B): the 19-function C replay gap is closed. D5.1 to D5.3 stay SKIPPED: null-pointer and input-mutation sweeps for the 19 are not done.
F1 re-run (2026-12-07): `python3 -I tools/sverif/fresh_points.py` ran with mpmath and scipy; the table was regenerated (X-route last-digit differences and header versions only) and `cargo test --offline --test sverif` passes 9 tests. D2.x, D3.x, D4.7, D4.18 to D4.20, D7.4, D7.5 stay SKIPPED for the named reasons in their rows; the full gate was not run here (Wine blocker, D7.8).
F2 closed (row VIEWF-SVERIF-FIX-R3-2-FUNCTION-DOC-POLICY): every public function doc states its f32 arithmetic policy, domain and units (D6.5 yes). D6.1 to D6.3 and D6.6 stay SKIPPED: the item-by-item audit of types, members and bindings is not done.
The lowest open grade is B; follow-up rows are in docs/sverif/followups.md.
SVERIF: B 2026-12-06 8073744

F3 (R3-3): null-pointer and mutation replay for the later functions is in capi/tests/replay.rs (later_null_and_mutation_both_types). D5.1 to D5.3 are yes; the gray enclosure function has null-pointer cases and fixture rows but no argument mutation sweep.
Recheck 3 (2026-12-07, base a38f399): fix rows R3-1, R3-2 and R3-3 are merged. No test in tests/sverif.rs was ignored, so no ignore attribute was removed.
Tools: `python3 -I -c 'import mpmath'` works (mpmath 1.3.0, scipy 1.16.3). `python3 -I tools/sverif/fresh_points.py` ran in 10 s; the regenerated tests/sverif/generated/fresh_points.tsv is byte-identical to the committed table: 438 rows, all 45 functions, at least 3 points each, X values for 26 functions. The earlier text "fresh table covers original 26 only" is stale.
New tests in tests/sverif.rs: min_positive_and_max_give_finite_value_or_error (MIN_POSITIVE and MAX in each sign-ruled argument of all 45, both types: a value is finite or an error), two_invalid_arguments_report_the_first (every pair of NaN arguments of all 45, both types: the error equals the error of the first argument alone), common_length_scale_keeps_factors (all-length geometric functions at 2^-100 and 2^100 in f64, 2^-40 and 2^40 in f32: factor within 2 k eps scale of the unscaled factor and in [0,1]).
`cargo test --offline --test sverif`: 12 passed, 0 failed, 0 ignored, 0.1 s.

| Statement ids (recheck 3) | Result | Evidence |
|---|---|---|
| D2.1 to D2.18 | yes | fresh_points_f64 and fresh_points_f32: every one of the 45 functions at 3 or more fresh points, type-rounded inputs, O bound k eps scale from the table header rules, X checked where present (26 functions, 30 or more cross values). Table regenerated byte-identical. |
| D2.19 | yes | src/rectangle_pairs.rs `SERIES_TERMS: u32 = 24` with the `exp_m1(-k ln_1p(q))` form; ln_1p, atan2 or hypot in 7 modules. Fresh points each side of x=1/4 and min(W,H)=1 pass the O bound. Root-difference forms are checked by accuracy only. |
| D2.20 | yes | Fresh-point bounds use the component scale column of the generator (corner sums, annulus, strips, summation, network). |
| D3.1 | yes | every_float_argument_rejects_nonfinite_inputs (NaN, both infinities, every argument), scalar_bounds_and_both_error_variants (+0, -0, -1, least subnormal each side), min_positive_and_max_give_finite_value_or_error (MIN_POSITIVE, MAX). |
| D3.2 | yes | two_invalid_arguments_report_the_first; relation field names in range_predicates_and_adjacent_endpoints. |
| D3.3 to D3.18 | yes | range_predicates_and_adjacent_endpoints, scalar_bounds_and_both_error_variants, relation_clamps_and_degenerate_triangle_endpoints, network_sizes_row_bounds_singular_and_conservation, both types. |
| D3.19 | yes | common_length_scale_keeps_factors; NoValue and InvalidInput both reached in scalar_bounds_and_both_error_variants. |
| D4.7 | yes | tests/tubes_2d.rs touching limits; strip_to_cylinder agrees with the scipy integral X at 4 fresh values. |
| D4.18 to D4.20 | yes | tests/gray_network.rs compares the 2-surface solve with two_surface_exchange; network_properties: conservation, equal eb gives zero flow, black surface identity; gray_enclosure_heat_flows X (numpy solve) at 6 values; common_length_scale_keeps_factors; f32 oracle uses rounded inputs (replay_fresh asserts it). |
| D7.4 | yes | Bounds are k eps scale with k >= 16 from the generator; X is checked in addition to O, never in place of it; no 1000 eps or percent allowance remains. |
| D1.23 | SKIPPED | Upstream implementation inventory: PROVENANCE.md permits documentation only; no inventory was made. |
| D6.1, D6.2, D6.3, D6.6 | SKIPPED | The item-by-item audit of types, constants, members and bindings (units, domain, citation basis, release scope) is not done. |
| D7.5 | SKIPPED | The per-spec audit of O, X disposition and P coverage in each named test file is not done. |
| D7.8 | see below | Gate result of this row. |

F1 (B) narrowed: D2.x, D3.x, D4.7, D4.18 to D4.20 and D7.4 are closed by the evidence above. Still open: D1.23, D6.1 to D6.3, D6.6, D7.5. No check found wrong code. D5.1 to D5.3 yes (R3-3), D6.5 yes (R3-2).
D7.8 yes: `TMPDIR` and `XDG_CACHE_HOME` set to run-local folders under target/, `bash tools/gate.sh` on the head of this row: exit 0, last line `GATE GREEN` (Wine stage passed). D7.8 is closed.
Lowest open grade: B (F1: D1.23, D6.1 to D6.3, D6.6, D7.5 still SKIPPED). Follow-up rows are in docs/sverif/followups.md.
SVERIF: B 2026-12-07 a38f399


Repair audit (VIEWF-SVERIF-FIX-OPEN-FINDINGS)

This section supersedes the historical open-status descriptions above. It does not
assign a grade. The original checklist and historical measurements remain unchanged.
The checklist covers 45 functions in 18 specs. The current checkout also has the
polygon spec, so the route matrix includes it without enlarging the original claim.

D1.23: unavailable for inventory. There is no authorized upstream view-factor
implementation or public API documentation snapshot in `docs/sources/`. The only
permitted package documentation in PROVENANCE.md concerns mpmath, numpy and scipy
as numerical tools; their numerical integrators are not upstream view-factor APIs.
The Howell catalogue has unchecked terms and must not be opened. No public function
names from it can honestly be enumerated here. PLAN.md exclusions (Monte Carlo,
networks in the original release, general polygons, finite coaxial cylinders,
cones, spectral/directional physics and units infrastructure) classify project
scope, not an unread upstream API. Thus D1.23 remains SKIPPED with this named
repository/source-authorization limitation. No upstream comparison is claimed.

D7.5 route audit: each row below names its spec stem, Rust integration-test target,
O replay tests, X disposition and P tests. Both precisions are replayed unless a
cell says otherwise. O uses the generator's k*eps*scale bound, with cancellation
component scales retained. X is an independent integral or linear solve, checked
in addition to O; it is never an upstream implementation comparison. A missing X
column is unavailable, not a passing comparison. Original fixtures are replayed
by tests/common; later data files have their own column readers.

| Spec | Test target | O tests | X disposition | P tests |
| --- | --- | --- | --- | --- |
| `annulus_pairs` | `annulus_pairs` | `generated_f64`, `generated_f32` | present: scipy quadrature, four rows per function in f64 (eight total); unavailable in f32 | `reciprocity_splitting_and_disk_limits` |
| `coaxial_cylinders` | `coaxial_cylinders` | `references_enclosure_reciprocity_limits_precision_and_errors` | present: scipy quadrature, eight per function in f64; unavailable in f32 | `references_enclosure_reciprocity_limits_precision_and_errors` (enclosure, reciprocity, concentric limit, scale and precision) |
| `cylinder_enclosure` | `cylinder_enclosure` | `replay_f64`, `replay_f32` | unavailable: x is absent; O/S derives from disks and enclosure identities | `end_sums_to_one`, `side_sums_to_one`, `reciprocity_of_end_and_side`, `long_and_flat_limits`, `f32_agrees_with_f64` |
| `disk_pairs` | `disk_pairs` | `replay_f64`, `replay_f32` | present: scipy integral for coaxial_disks, eight f64 rows; unavailable for annulus and f32 | `reciprocity_of_coaxial_disks`, `annulus_with_zero_inner_radius_is_the_disk`, `adjacent_annuli_sum_to_the_span`, `view_factor_rises_with_target_radius`, `f32_agrees_with_f64` |
| `element_disk_offset` | `element_disk_offset` | `generated_f64`, `generated_f32` | present: scipy surface integrals, eight f64 rows per function; unavailable in f32 | `coaxial_additivity_decay_and_precision`, `nonfinite_and_argument_order` |
| `element_offset` | `element_offset` | `generated_f64`, `generated_f32` | present: scipy surface integrals, eight f64 rows per function; unavailable in f32 | `corners_tiles_symmetry_and_precision` (corners, tiles, mirrors, height split and precision) |
| `element_views` | `element_views` | `replay_f64`, `replay_f32` | present: scipy integral for perpendicular rectangle and disk, eight each in f64; unavailable for parallel rectangle, sphere and f32 | `four_large_parallel_rectangles_sum_to_one`, `large_coaxial_disk_tends_to_one`, `large_perpendicular_rectangle_near_the_element`, `f32_agrees_with_f64` |
| `gray_exchange` | `gray_exchange` | `generated_f64`, `generated_f32` | present: independent numpy linear solves in both precisions | `black_reciprocity_shields_and_precision` (black limit, reciprocity, shield order, precision and disappearing path) |
| `gray_network` | `gray_network` | `generated_f64`, `generated_f32` | present: independent numpy linear solves in both precisions | `generated_f64`, `generated_f32` (per-component conservation, black surfaces, equal eb and two-surface identity) |
| `offset_rectangles` | `offset_rectangles` | `replay_f64`, `replay_f32` | unavailable: fixture x is absent; mpmath source-area quadrature is S | `equal_opposed_matches_parallel_rectangles`, `reciprocity_of_areas`, `translation_does_not_change_f`, `target_halves_sum_to_the_whole`, `f32_agrees_with_f64` |
| `perp_offset` | `perp_offset` | `generated_f64`, `generated_f32` | present: scipy quadrature, eight f64 rows; unavailable in f32 | `common_edge`, `splitting_reciprocity_and_precision` |
| `rectangle_pairs` | `rectangle_pairs` | `replay_f64`, `replay_f32` | present: scipy integral for parallel rectangles, eight f64 rows; unavailable for perpendicular rectangles and f32 | `cube_faces_sum_to_one`, `box_faces_sum_to_one`, `symmetry_and_reciprocity`, `limits`, `f32_agrees_with_f64` |
| `relations` | `relations` | `replay_f64`, `replay_f32` | unavailable: exact algebraic relations, no independent package comparison | `reciprocity_round_trip`, `reciprocity_limits`, `summation_limits`, `inputs_are_checked_in_order` |
| `sphere_offset` | `sphere_offset` | `generated_rows` | present: scipy surface integrals on f64 value rows; unavailable in f32 | `geometric_properties` (corners, tiling, disk limit, triangle splits, reflection and winding), `nonfinite_vertices_and_check_order` |
| `sphere_views` | `sphere_views` | `replay_f64`, `replay_f32` | present: scipy solid-angle integral for disk, eight f64 rows; unavailable for other functions and f32 | `large_targets_tend_to_one_half`, `small_disk_is_the_far_limit`, `concentric_ratio_is_exact`, `f32_agrees_with_f64` |
| `strips_2d` | `strips_2d` | `replay_f64`, `replay_f32` | present: scipy integral for parallel strips, eight f64 rows; unavailable for other functions and f32 | `offset_strips_obey_reciprocity`, `common_edge_at_right_angle_matches_perpendicular`, `offset_zero_matches_parallel_strips`, `f32_agrees_with_f64` |
| `tubes_2d` | `tubes_2d` | `replay_f64`, `replay_f32` | present: scipy strip integral, eight f64 rows; unavailable for other functions and f32 | `touching_cylinders`, `touching_tubes`, `symmetric_strip`, `f32_agrees_with_f64`; reverse cylinder-to-strip reciprocity is unavailable as an independent public API (see limitation below) |
| `unequal_tubes` | `unequal_tubes` | `rows_f64`, `rows_f32` | present: scipy surface integral, eight f64 rows; unavailable in f32 | `equal_radii_match_parallel_cylinders`, `reciprocity`, `falls_with_distance`, `f32_near_f64` |
| `polygon` | `polygon` | `fixture_rows_match_mpmath` (f64); `single_precision_agrees` checks f32 closed forms | unavailable: no general polygon X; nested mpmath contour integral is S | `reciprocity_by_swapping`, `box_faces_sum_to_one`, `facing_away_and_coplanar_give_zero`, `single_precision_agrees`, `invalid_inputs` |

The spec's strip/cylinder reciprocity property has no reverse public function;
`symmetric_strip` proves splitting, not reverse reciprocity. Its independent
strip integral is checked in O/S/X and tests/sverif.rs fresh_points_f64/f32.
A true independent reverse-emitter integration is not asserted by the named
module test. D7.5 has a completed audit, with this explicit coverage limitation.
The annulus spec says eight f64 rows: that is eight total (four per function),
as enforced by generated_f64. No fixture was enlarged or its bound weakened.
The matrix is checked by tests/doc_examples/sverif_audit.rs
`every_spec_has_a_route_and_property_audit`; it fails if a spec or named test
loses its evidence row. It does not claim that text matching proves the physics.

D6 public-item audit

This inventory covers the original D1/D5 checklist. D6.1/D6.2: the 45 rows
below transcribe each function's Domain and units line. Every function has an
Errors section naming InvalidInput and NoValue; tests/sverif.rs and the named
module replays check argument order and boundaries. Exact forms have no empirical
validity interval. D6.3: local method pages provide derivations/API contracts;
original book/catalogue citations retain read:none and missing locators. Finite
coaxial-cylinder and triangle formulas are spec-supplied forms with O/S/X checks,
not evidence of reading a publication. Their original-source citation gap cannot
be closed from repository sources. D6.3 remains SKIPPED for those unread sources;
honest provenance and helper API-contract documentation are repaired.

| Public function | Documented domain and units |
| --- | --- |
| `annulus_to_coaxial_disk` | finite `0 <= r_inner < r_outer`, `r2`, `h` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor. |
| `annulus_to_coaxial_annulus` | finite `0 <= r1_inner < r1_outer`, `0 <= r2_inner < r2_outer`, `h > 0`; lengths in one unit (only their ratios count). The result is a dimensionless view factor. |
| `coaxial_cylinders_outer_to_inner` | `r_inner`, `r_outer`, `l` finite and > 0, `r_outer > r_inner`; lengths in one unit (only their ratios count). The result is a dimensionless view factor. |
| `coaxial_cylinders_inner_to_outer` | `r_inner`, `r_outer`, `l` finite and > 0, `r_outer > r_inner`; lengths in one unit (only their ratios count). The result is a dimensionless view factor. |
| `coaxial_cylinders_outer_to_self` | `r_inner`, `r_outer`, `l` finite and > 0, `r_outer > r_inner`; lengths in one unit (only their ratios count). The result is a dimensionless view factor. |
| `coaxial_cylinders_outer_to_end` | `r_inner`, `r_outer`, `l` finite and > 0, `r_outer > r_inner`; lengths in one unit (only their ratios count). The result is a dimensionless view factor. |
| `cylinder_end_to_end` | `r`, `h` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor. |
| `cylinder_end_to_side` | `r`, `h` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor. |
| `cylinder_side_to_end` | `r`, `h` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor. |
| `cylinder_side_to_self` | `r`, `h` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor. |
| `coaxial_disks` | `r1`, `r2`, `h` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor. |
| `disk_to_coaxial_annulus` | `r1`, `h` finite and > 0, finite `0 <= r_inner < r_outer`; lengths in one unit (only their ratios count). The result is a dimensionless view factor. |
| `element_to_parallel_disk_offset` | finite `r > 0`, `h > 0`, `e >= 0`; lengths in one unit (only their ratios count). The result is a dimensionless view factor. |
| `element_to_parallel_annulus_offset` | finite `0 < r_inner < r_outer`, `h > 0`, `e >= 0`; lengths in one unit (only their ratios count). The result is a dimensionless view factor. |
| `element_to_parallel_rectangle_offset` | finite `x0 < x1`, `y0 < y1` (any sign), `c > 0`; lengths in one unit (only their ratios count). The result is a dimensionless view factor. |
| `element_to_perpendicular_rectangle_offset` | finite `d > 0`, `y0 < y1` (any sign), `0 <= z0 < z1`; lengths in one unit (only their ratios count). The result is a dimensionless view factor. |
| `element_to_parallel_rectangle` | `a`, `b`, `c` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor. |
| `element_to_perpendicular_rectangle` | `a`, `b`, `c` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor. |
| `element_to_coaxial_disk` | `r`, `h` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor. |
| `element_to_sphere` | `r`, `d` finite and > 0, `d > r`; lengths in one unit (only their ratios count). The result is a dimensionless view factor. |
| `two_surface_exchange` | `e1`, `e2`, `f12` in `(0, 1]` (dimensionless); `a1`, `a2` finite and > 0 in one area unit. The result is a dimensionless exchange factor. |
| `reradiating_exchange` | `e1`, `e2`, `f12` in `(0, 1]` (dimensionless); `a1`, `a2` finite and > 0 in one area unit. The result is a dimensionless exchange factor. |
| `shielded_plates_exchange` | `e1`, `e2`, `e_shield` in `(0, 1]` (dimensionless); `shields` is a count. The result is a dimensionless exchange factor. |
| `gray_enclosure_heat_flows` | `n >= 1`; `f` finite in `[0, 1]` (dimensionless), `area` finite and > 0 (area unit A), `emissivity` in `(0, 1]`, `eb` finite and >= 0 (power per area, unit E). Each `q` is a heat flow in units of E times A. |
| `parallel_rectangles_offset` | finite [`Rect`] bounds with `x0 < x1`, `y0 < y1`, and `z` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor. |
| `perpendicular_rectangles_offset` | finite [`Rect`] bounds with `x0 < x1`, `y0 < y1`, and `x0 >= 0`; lengths in one unit (only their ratios count). The result is a dimensionless view factor. |
| `parallel_rectangles` | `a`, `b`, `c` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor. |
| `perpendicular_rectangles` | `w`, `h`, `l` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor. |
| `reciprocity` | `f12` finite in `[0, 1]` (dimensionless); `a1`, `a2` finite and > 0 in one area unit. The result is a dimensionless view factor. |
| `summation_remainder` | each item finite in `[0, 1]` (dimensionless view factors). The result is a dimensionless view factor. |
| `sphere_to_parallel_rectangle_offset` | finite `x0 < x1`, `y0 < y1`, `h > 0`; lengths in one unit (only their ratios count). The result is a dimensionless view factor. |
| `sphere_to_coaxial_annulus` | finite `0 <= r_inner < r_outer`, `h > 0`; lengths in one unit (only their ratios count). The result is a dimensionless view factor. |
| `sphere_to_triangle` | finite vertex coordinates of a nondegenerate triangle whose plane is clear of the center; lengths in one unit (only their ratios count). The result is a dimensionless view factor. |
| `sphere_to_coaxial_disk` | `r`, `h` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor. |
| `sphere_to_rectangle_corner` | `a`, `b`, `h` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor. |
| `concentric_spheres` | `r_inner`, `r_outer` finite and > 0, `r_outer > r_inner`; lengths in one unit (only their ratios count). The result is a dimensionless view factor. |
| `crossed_strings` | `crossed`, `uncrossed`, `w1` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor. |
| `parallel_strips` | `w`, `h` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor. |
| `strips_common_edge` | `w1`, `w2` finite and > 0 in one length unit; `angle` in radians, strictly between 0 and pi. The result is a dimensionless view factor. |
| `parallel_strips_offset` | `w1`, `w2`, `h` finite and > 0, `s` finite (any sign); lengths in one unit (only their ratios count). The result is a dimensionless view factor. |
| `parallel_cylinders` | `r`, `d` finite and > 0, `d >= 2 r`; lengths in one unit (only their ratios count). The result is a dimensionless view factor. |
| `concentric_cylinders` | `r_inner`, `r_outer` finite and > 0, `r_outer > r_inner`; lengths in one unit (only their ratios count). The result is a dimensionless view factor. |
| `plane_to_tube_row` | `d`, `s` finite and > 0, `s >= d`; lengths in one unit (only their ratios count). The result is a dimensionless view factor. |
| `strip_to_cylinder` | `r`, `c` finite and > 0, `c > r`, finite `b1 < b2`; lengths in one unit (only their ratios count). The result is a dimensionless view factor. |
| `parallel_cylinders_unequal` | `r1`, `r2`, `d` finite and > 0, `d >= r1 + r2`; lengths in one unit (only their ratios count). The result is a dimensionless view factor. |

Helper audit (D1.19/D1.20, Rect and VERSION):

| Item | Units, domain, errors and basis |
| --- | --- |
| Float | Caller-assigned units, f32/f64 only. C1 arithmetic contract; mathematical exceptions yield IEEE values rather than Error. Trait rustdoc now states this. |
| ZERO, ONE, TWO, HALF, PI | Dimensionless nearest representable constants. C1 contract. No errors. |
| NAN | Quiet NaN sentinel; no physical units or physical domain. C1 contract. |
| EPSILON, MAX, MIN_POSITIVE, MANTISSA_DIGITS | Dimensionless type metadata; the last is a bit count. C1 contract. No errors. |
| from_f64, to_f64 | Preserve units. Conversion rounding/overflow explicit; to_f64 exact. C1 contract. |
| abs, sqrt, hypot | Absolute value preserves units; sqrt takes square-root units; hypot accepts matching units. Negative sqrt, NaN/infinity behavior explicit. C1/libm primitive contract. |
| atan, atan2, asin | Radians out; atan/asin dimensionless in, atan2 matching input units. asin requires [-1,1]. Exceptional values explicit. C1/libm contract. |
| sin, cos | Finite radians in, dimensionless out; nonfinite input gives NaN. C1/libm contract. |
| exp_m1, ln, ln_1p | Dimensionless; real exponential inputs, positive logarithm inputs, ln_1p input greater than -1. Boundaries/overflow/NaN explicit. C1/libm contract; false exact-small-input claims removed. |
| is_nan, is_finite | All values accepted, unitless boolean results. C1 contract; no errors. |
| Error, InvalidInput, NoValue | Unitless diagnostics. InvalidInput names a bad argument; NoValue includes relations, overflow and singular solves. C3 contract; non-exhaustive example compiles. |
| InvalidInput.name, InvalidInput.reason, NoValue.reason | Unitless static text; argument identifier or reason for failure. C3 contract. |
| Rect, x0, x1, y0, y1 | Finite coordinates in one length unit, ordered bounds. Construction stores values; consumers report r1/r2 InvalidInput or arithmetic NoValue. Cartesian/API-contract basis now explicit. |
| VERSION | Unitless semantic-version metadata from Cargo; reading cannot fail. API-contract basis now explicit. |

D6.4/D6.5: existing VERSION/Float examples and per-function arithmetic statements
are retained. Error/Rect now also have executable examples. Finite coaxial f32
promotion and intermediate rounding remain unchanged. tests/doc_examples/sverif_audit.rs
public_numeric_helpers_document_units_domains_and_basis guards the helper fixes;
Rust doctests exercise their examples. This does not claim a new example audit
of all later binding exports.

D6 binding-doc audit: docs/c-api.md, docs/wasm.md, docs/python.md and docs/go.md
map D5 function names to Rust names. Their shared contract section now carries
units, domain, errors and method basis to every mapped function. Existing sections
state pointer/list/slice constraints and binding error representations. Rect fields
inherit length units; statuses, counts, indices, addresses, names and version text
have no physical units. Bindings are API contracts, not radiation equations.
Numerical evidence remains the D5 C, Node, Python and Go replays above.

D6.6: PLAN.md and docs/release-checklist-0.1.md describe the original 26-function
release. Nineteen later spec-defined functions bring the historical check to 45.
The current checkout further contains cones/frusta and polygon integration,
number forms, uncertainty and batch APIs. These do not enlarge the historical
numerical check retroactively. C, WebAssembly, Python and Go exist despite original
PLAN deferrals. The release checklist and binding guides now make this distinction.
Publication and upstream verification are not implied by installation examples.

The audit regressions run as tests/doc_examples.rs module sverif_audit. This
repository-only target is already excluded from the crate package: specs and
verification reports are repository evidence, not packaged runtime inputs.

Focused validation of this repair (full gate reserved for the factory):

- All 19 spec targets in the matrix passed (offset_rectangles separately from the other 18 targets).
- tests/doc_examples.rs: 14 passed, including both sverif_audit regressions; tests/sverif.rs: 12 passed; tests/offset_rectangles.rs: 8 passed.
- capi/tests/replay.rs: 4 passed, including later-function replay and null/mutation checks.
- Rust doctests: 112 passed in each of default and no-default-features modes; no_std library tests: 67 passed.
- Both audit regressions rejected the base documentation prefixes (missing helper API basis and missing route matrix), then passed with the repaired documentation.
- Public-function doc sections, page structure, user text, spec consistency, bibliography, lint-baseline integrity and fixture-manifest checks passed. No lint exception or weaker bound was introduced.
- Current-head full gate: not run in this session by explicit instruction; D7.8 awaits factory confirmation. No current grade is assigned.


Independent recheck (2027-01-01, supplied base 4be1b24da013fe8ba9ed47e5f5c84384a490de52)

This recheck supersedes earlier statement statuses and repair dispositions.
The evidence below was rerun independently; no numerical implementation changed.
The full gate is reserved for factory validation by the session instructions.

Focused evidence from this independent recheck

All Cargo commands used `nice -n 10`, `--offline --locked -j 2`. Commands below
are focused targets, not a substitute for the factory gate.

| Command / inspection | Observed result | Disposition |
| --- | --- | --- |
| `cargo test --offline --locked -j 2 --test sverif --test doc_examples --test docs_uncertainty --test replay_guard` | 12 + 14 + 3 + 12 passed; zero failures and ignored tests | Closes fresh-reference, input-boundary, helper-contract, route-mapping and Python guide-ordering repair claims within their stated scope. |
| `cargo test --offline --locked -j 2 --test annulus_pairs --test coaxial_cylinders --test cylinder_enclosure --test disk_pairs --test element_disk_offset --test element_offset --test element_views --test gray_exchange --test gray_network --test offset_rectangles --test perp_offset --test rectangle_pairs --test relations --test sphere_offset --test sphere_views --test strips_2d --test tubes_2d --test unequal_tubes --test polygon` | All 19 targets passed; zero failed or ignored; slowest target 0.63 s | Closes missing route-matrix execution (D7.5); does not prove properties absent from the tests. |
| `cargo test --offline --locked -j 2 -p ricemath-viewfactor-capi --test replay` | 4 passed, zero failed or ignored; 0.05 s | F3 C replay/null/mutation repair closed (D5.1–D5.3). |
| `cargo test --doc --offline --locked -j 2` | 112 passed, zero failed or ignored | VERSION, Float, Error and Rect example repairs verified; D6.4 remains incomplete for the full inventory. |
| In `go/`: `go test -count=1 -run '^TestDocsGo' .` | exit 0; package passed in 0.016 s | Retained Go guide-ordering finding closed. |
| `python3 -I tools/bibliography.py --check` and `python3 -I tools/bibliography_methods.py --check` | exit 0; bibliography: ok | Honest citation/method disclosure verified; original-source gaps remain open. |
| `python3 -I tools/check_specs.py` | 19 specs, 46 functions, 46 implemented, all consistent | Current inventory consistent; historical numerical scope remains 45. |
| `python3 -I tools/check_fixtures.py` | 9 files match tests/fixtures/MANIFEST | No protected fixture changed. |
| `python3 -I tools/lint/check_fn_docs.py`, `python3 -I tools/check_pages.py`, `python3 -I tools/check_user_text.py`, `python3 -I tools/lint/check_lints.py`, `python3 -I tools/check_basics.py` | all exit 0; pages, user text, lint standard v1 and basics report ok | Documentation structure and fixed lint baseline retained. |
| Source inventory: `docs/sources/`, `PROVENANCE.md`, `docs/missing-citations.txt`, joined bibliography function entries | Only CI template sources are present; five formulas retain read:none and missing locators | F1a/F1c remain named source limits at B. No prohibited source was opened. |
| `src/float.rs` trait rustdoc and public constants | The example uses hypot/from_f64/to_f64; MANTISSA_DIGITS is documented but absent from that example | F2/F3 D6.4 remains partly open at B. Internal unit assertions are not public usage examples. |
| `tests/tubes_2d.rs` symmetric_strip and fresh forward O/X integration | Strip splitting and forward integration, with no independent reverse-emitter integration | F1b D4.7 remains partly open at B; the earlier yes overstated the evidence. |

The fresh generator was run with its destination write intercepted in memory,
so the dated header could be compared without rewriting a generated fixture.
The exact rerunnable check is:

```python
from pathlib import Path
from unittest.mock import patch
import runpy
import sys

path = Path("tests/sverif/generated/fresh_points.tsv")
committed = path.read_text()
captured = []
original_write = Path.write_text

def capture(target, data, *args, **kwargs):
    if target.resolve() == path.resolve():
        captured.append(data)
        return len(data)
    return original_write(target, data, *args, **kwargs)

sys.argv = ["tools/sverif/fresh_points.py"]
with patch.object(Path, "write_text", capture):
    runpy.run_path("tools/sverif/fresh_points.py", run_name="__main__")
assert len(captured) == 1
rows = lambda text: [line for line in text.splitlines() if not line.startswith("#")]
assert rows(committed) == rows(captured[0])
assert len(rows(captured[0])) - 1 == 438
print("PASS: 438 fresh reference rows reproduced; committed table unchanged")
```

Run that block with Python 3; `python3 -I -c 'import mpmath'` succeeds here.
Installed versions: Python 3.14.4, mpmath 1.3.0, numpy 2.3.5, scipy 1.16.3.
The generated header date is 2027-01-01 instead of the committed 2026-12-07;
all remaining header metadata matches. scipy emits a maximum-subdivision warning
on quadrature; the independently screened X values and every O/scale/k row still
reproduce exactly. This does not upgrade coarse X quadrature to an upstream proof.

The mw-test wrapper was attempted twice but selected Python test paths as Cargo
arguments and exited 1 before running tests. The explicit focused Cargo commands
above then passed. No whole-gate command was run.

Additional checks: `cargo test --offline --locked -j 2 --no-default-features --lib`
passed all 70 library tests. `cargo test --doc --offline --locked -j 2
--no-default-features` passed all 112 doctests. The offline locked WebAssembly
release build succeeded. `node --test wasm/tests/uncertain.mjs` then passed
all 7 scenarios with zero failures or skips, including plain-call ordering in
the guides and declarations. The final doc_examples/docs_uncertainty rerun
passed 14 and 3 tests after the report changes.

Final finding dispositions

| Finding | Status | Grade | Evidence / remaining limit |
| --- | --- | --- | --- |
| F1 numerical references, boundaries, network properties, units/domains, release scope and route audit | CLOSED for those portions | A | Fresh regeneration, 12 SVERIF tests, all 19 matrix targets, 14 documentation tests, 12 rejection guards and documentation/bibliography checks pass as recorded above. |
| F1a upstream inventory (D1.23) | OPEN, source limit | B | No authorized upstream view-factor API snapshot is present; Howell terms remain unchecked. The unavailable-inventory disposition is honest, but it does not supply that comparison. |
| F1b strip/cylinder reverse reciprocity (D4.7) | OPEN, coverage gap | B | Forward quadrature and strip splitting pass; neither computes independent reverse-emitter reciprocity. A reverse public API is not required for a future independent integral. |
| F1c original citations (D6.3) | OPEN, source limit | B | Five formulas retain unread references/missing locators. The existing numerical agreement and truthful metadata cannot close original-source verification; an authorized source or complete local derivation is needed. No denied source may be used. |
| F2/F3 named helper examples and f32 arithmetic policy (D6.5 and part of D6.4) | CLOSED for those portions | A | Default and no_std doctests pass; helper-contract regression and f32 fresh reference replays pass. |
| F2/F3 complete example inventory (remainder of D6.4) | OPEN, coverage gap | B | No complete item-to-example map; Float::MANTISSA_DIGITS is one concrete public-member example gap. |
| F3 later-function C replay, null and mutation checks (D5.1–D5.3) | CLOSED | A | C replay target: all 4 tests pass, including both later-function regressions. |
| F4 current-head full gate (D7.8) | OPEN, factory validation pending | B | Whole-gate execution was prohibited for this session. Factory must observe exit 0 and final line GATE GREEN on this head. |

Final consistency check: all 111 checklist statements appear exactly once in
the current table; the five open grades are B and agree with the final line and
follow-ups. The rerunnable generator block above also passed verbatim.

The lowest grade among the five open findings is B. No A result is assigned
by accepting a repair label, by waiving a source restriction, or by treating a
focused check as a current-head full gate. The current follow-ups contain only
these open dispositions. Earlier green gate evidence remains historical.

SVERIF: B 2027-01-01 4be1b24da013fe8ba9ed47e5f5c84384a490de52
