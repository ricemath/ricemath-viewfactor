KEY_TAIL: SVERIF-FIX-R3-1-REGENERATE-FRESH-POINTS
TITLE: Regenerate fresh oracle points and close D2 D3 D7
SIZE: m
DEPENDS_ON: none
TEXT:
F1: mpmath was not importable by python3 -I and the alternative interpreter was not run, so D2.x, D3.x, D4.7, D4.18 to D4.20, D7.4, D7.5 stay SKIPPED. No ignored test exists to turn on. Run tools/sverif/fresh_points.py with an interpreter that has mpmath and scipy, compare with the committed table, and grade each statement.
Files it may change: tools/sverif/fresh_points.py, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given an interpreter with mpmath and scipy, when the generator runs, then the table equals the committed table or the difference is recorded.
2. Given the table, when `cargo test --offline --test sverif` runs, then every test passes in under one minute.
3. Given docs/sverif/report.md, when it is read, then each D2.x, D3.x, D7.4 and D7.5 statement is yes with evidence or SKIPPED with a named reason.

KEY_TAIL: SVERIF-FIX-R3-2-FUNCTION-DOC-POLICY
TITLE: State the f32 policy in each function doc
SIZE: m
DEPENDS_ON: none
TEXT:
F2 (D6.5), D6.1 to D6.3, D6.6: per-function docs do not state the f32 arithmetic policy, domain and units. No ignored test to turn on. No implementation change.
Files it may change: the doc comments of src/*.rs, docs/sverif/report.md.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given each public function, when its doc is read, then it states the f32 policy, domain and units.
2. Given `cargo test --doc --offline`, when it runs, then all examples pass.
3. Given docs/sverif/report.md, when it is read, then D6.5 is yes with this evidence.

KEY_TAIL: SVERIF-FIX-R3-3-CAPI-NULL-MUTATION
TITLE: Add null-pointer and mutation replay for 19 C functions
SIZE: m
DEPENDS_ON: none
TEXT:
F3 (D5.1 to D5.3): null-pointer cases and input mutations are not repeated for the 19 later functions in capi/tests/replay.rs. No ignored test to turn on.
Files it may change: capi/tests/replay.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given each of the 19 functions, when a null pointer is passed, then the named status is returned.
2. Given each input mutation of the original 26, when applied to the 19, then the status equals the core error.
3. Given docs/sverif/report.md, when it is read, then D5.1 to D5.3 are yes or SKIPPED with a reason.
