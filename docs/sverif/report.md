SVERIF verification report, 2026-12-06, base 6cc670c5544cdb01b77e38c3047bdc8016c4b889.

The 2027-01-01 independent recheck below is the current verdict. Earlier dated entries are history; their environment failures and repair claims are not current evidence. Grade B remains a limited verification result for the historical 45-function checklist. Grouped cells enumerate every checklist id; yes applies to the stated evidence, and SKIPPED never means yes.

| Statement ids in docs/sverif/dod.md | Result | Evidence |
|---|---|---|
| D1.1, D1.2, D1.3, D1.4, D1.5, D1.6, D1.7, D1.8, D1.9, D1.10, D1.11, D1.12, D1.13, D1.14, D1.15, D1.16, D1.17, D1.18, D1.19, D1.20, D1.21, D1.22 | yes | `tools/check_specs.py`: 18 specs, 45 functions, 45 implemented; gate compiles both-type module tests. `src/float.rs`, `src/error.rs`, `src/lib.rs` expose the stated contracts and original root exports. No placeholder search hits in src/ or planned specs. |
| D1.23 | SKIPPED | F1: authorized upstream implementation inventory unavailable; PROVENANCE.md permits documentation, not scipy source. |
| D1.24, D1.25 | yes | PLAN.md scope distinction retained; Cargo.toml has libm only, no dev dependencies, publish=false and dual licence; src/lib.rs forbids unsafe and gate builds no_std. |
| D2.1, D2.2, D2.3, D2.4, D2.5, D2.6, D2.7, D2.8, D2.9, D2.10, D2.11, D2.12, D2.13, D2.14, D2.15, D2.16, D2.17, D2.18, D2.19, D2.20 | SKIPPED | F1 (2026-12-07 rerun with mpmath 1.3.0 and scipy 1.16.3: table regenerated, 20 rows differ from the committed table only in last digits of the X-route column and the header versions, all 9 sverif tests pass in 0.1 s): fresh table covers original 26 only; 50-digit mpmath 1.3.0 provenance is retained. Active f64 checks and exactly representable f32 subset pass with header component scales and k=16; full rounded-f32, additions, fresh method-derived bounds and X regeneration need new generator points beyond the original 26 (not available in this row's scope). Existing per-module fixture tests pass but do not replace this fresh-point requirement. |
| D3.1, D3.2, D3.3, D3.4, D3.5, D3.6, D3.7, D3.8, D3.9, D3.10, D3.11, D3.12, D3.13, D3.14, D3.15, D3.16, D3.17, D3.18, D3.19 | SKIPPED | F1: the generator now runs (mpmath 1.3.0, scipy 1.16.3) but it makes only the fixed point list for the original 26; exhaustive adjacent-value and special-input oracle sweeps for all 45 are not in it. Existing per-module fixtures check named errors; tests/sverif.rs adds NaN f64 and infinity f32 first-input checks for the original 26. This is partial evidence, not the complete sweep or an all-argument proof. |
| D4.1 | yes | tests/relations.rs: reciprocity_round_trip, reciprocity_limits, summation_limits; fixture replay in both types. |
| D4.2 | yes | tests/rectangle_pairs.rs: cube_faces_sum_to_one, box_faces_sum_to_one, symmetry_and_reciprocity, limits; sverif symmetry test. |
| D4.3, D4.4, D4.5, D4.6 | yes | tests/disk_pairs.rs: reciprocity, zero-inner and adjacent-annulus tests; tests/cylinder_enclosure.rs: end/side sums, reciprocity and limits; tests/sphere_views.rs: large_targets_tend_to_one_half/concentric_ratio_is_exact; tests/strips_2d.rs: offset/right-angle identities. |
| D4.7 | SKIPPED | F1: tests/tubes_2d.rs proves touching limits and symmetric strip behavior, but fresh independent strip/source integration is unavailable. |
| D4.8, D4.9, D4.10, D4.11, D4.12, D4.13, D4.14, D4.15, D4.16 | yes | Gate module tests pass tests/element_views.rs large-target/sphere tests; tests/offset_rectangles.rs reciprocity/translation/target halves; tests/annulus_pairs.rs reciprocity_splitting_and_disk_limits; tests/coaxial_cylinders.rs references_enclosure_reciprocity_limits_precision_and_errors; tests/element_offset.rs corners_tiles_symmetry_and_precision; tests/element_disk_offset.rs coaxial_additivity_decay_and_precision; tests/perp_offset.rs splitting_reciprocity_and_precision; tests/sphere_offset.rs geometric_properties; tests/unequal_tubes.rs reciprocity/equal radii/distance. |
| D4.17 | yes | tests/gray_exchange.rs: black_reciprocity_shields_and_precision. |
| D4.18, D4.19, D4.20 | SKIPPED | F1: tests/gray_network.rs replays generated O/X references in both types; a complete fresh conservation/equal-eb and common-scale campaign, including every rounded f32 oracle, is not available. |
| D5.1, D5.2, D5.3 | yes | capi/tests/smoke.c covers all 45 functions in both types; capi/tests/replay.rs replays the original 26 (replay_both_files, input_checks_both_types) and the 19 later functions (replay_later_functions_both_types) bit for bit with statuses and details. Row VIEWF-SVERIF-FIX-R3-3-CAPI-NULL-MUTATION adds test later_null_and_mutation_both_types: null out, null detail and null input pointers (rectangles, triangle points, gray arrays) for the 19, and NaN, infinity, negative and zero mutations of every argument of the 18 scalar-argument later functions, status and detail equal to the core. Gray enclosure array mutations are not swept (only null pointers and fixture rows). |
| D5.4, D5.5, D5.6 | yes | wasm/tests/check-types.mjs and replay.mjs check declared members, statuses, BAD_CALL, native bit replay and function coverage; gate builds and runs wasm. |
| D5.7, D5.8, D5.9, D5.10 | yes | Go module tests and go/replay_test.go validate O/X/error names; go/viewfactor_test.go TestErrors covers Is/As. go/cgo/viewfactorcgo_test.go entries covers original 26 and TestCgoAgreesWithPureGoOnEveryFixtureRow checks both precisions. Later cgo functions are outside the base surface. |
| D5.11, D5.12, D5.13 | yes | python/tests/test_part1.py/test_part2.py check native bits, types and per-call details; test_replay.py test_every_function_covered checks all 45 names; missing native library and mapped statuses have tests. No absent pyo3/SIMD binding is graded. |
| D6.1, D6.2, D6.3, D6.6 | SKIPPED | F1: public doc blocks and scope read; tools/lint/check_fn_docs.py passes function section checks. This does not prove units, API-contract citation basis, ranges and release consistency for every type/member/binding item; complete item-by-item semantic audit remains unverified. |
| D6.4 | yes | Public Rust examples now include VERSION in src/lib.rs and Float in src/float.rs. `cargo test --doc --offline --locked -j 2`: 48 passed, including both new examples (baseline: 46); no ignored tests. This closes the VERSION/Float example gap in F2/F3; binding coverage limitations elsewhere in this report are unchanged. |
| D6.5 | yes | Shared arithmetic policy is documented in src/lib.rs and src/float.rs. Each of the 45 public functions in src/*.rs now has an `Arithmetic:` line (caller-type `f32`/`f64` arithmetic; for the four `coaxial_cylinders_*` functions, `f64` intermediates rounded to `f32` before reciprocity and the enclosure sum) and a `Domain and units:` line (input ranges, one length unit or area unit, dimensionless result, angles in radians), each linked to the crate policy section. Doc comments only, no code line changed. `cargo test --doc --offline`: 48 passed, 0 ignored. |
| D7.1, D7.2, D7.3 | yes | tools/check_fixtures.py reports 5 manifest-matching files. Oracle sources do not import the crate. Original fixtures contain independent rounded-input metadata; retained fresh table explicitly names mpmath 1.3.0 and no upstream, unlike original 1.4.1 fixtures. No generated value was edited. |
| D7.4, D7.5 | SKIPPED | F1: the fresh table is regenerated and tests pass, but the full cross-spec bound/method/X-disposition audit is not complete. SVERIF now uses the fixture-header k=16 and cancellation scales, never its previous blanket 1000 eps or 2% allowance; unrounded f32 inputs are excluded from oracle comparisons. |
| D7.6, D7.7 | yes | Seven SVERIF tests assert numerical bounds, variants or input inequality; common::replay checks exact names. No ignored tests remain. Focused suite finishes under one second; no database/Petri/logfile behavior was added. |
| D7.8 | SKIPPED | F1: full gate runs passed all stages through Excel and XLL build/lint, then exited 1 at Wine: wineserver cannot mkdir its server directory under read-only /run/user/1000/wine. Retrying with run-local XDG_RUNTIME_DIR did not redirect it. GATE GREEN was not observed; this is an environment limitation, not a waived check. |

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
Evidence commands are being rerun; no new numerical implementation is authorized.
The full gate is reserved for factory validation by the session instructions.
