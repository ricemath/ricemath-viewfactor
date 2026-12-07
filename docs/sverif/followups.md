KEY_TAIL: SVERIF-FIX-R2-1-ORACLE-FRESH-POINTS
TITLE: Run fresh oracle points with mpmath and scipy
SIZE: m
DEPENDS_ON: none
TEXT:
F1: the oracle packages were not importable, so D2.x, D3.x, D4.7, D4.18 to D4.20, D7.4, D7.5 stay SKIPPED. No ignored test exists to turn on. Run tools/sverif/fresh_points.py where mpmath and scipy import, extend the point set to all 45 functions and both types, and add the checks to tests/sverif.rs.
Files it may change: tools/sverif/fresh_points.py, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given all 45 functions, when the generator runs, then tests/sverif.rs checks at least three fresh points per function and type, each absent from the fixture tables.
2. Given each range predicate, when tests/sverif.rs runs, then both error variants and adjacent endpoints meet the spec bounds in under one minute.
3. Given the checks, when docs/sverif/report.md is read, then each D2.x and D3.x statement is yes with evidence or SKIPPED with a named reason.

KEY_TAIL: SVERIF-FIX-R2-2-PUBLIC-DOC-EXAMPLES
TITLE: Add public doc examples and the f32 arithmetic policy
SIZE: m
DEPENDS_ON: none
TEXT:
F2, F3 (D6.4, D6.5): VERSION and Float lack examples, and function docs do not state the f32 policy. No ignored test to turn on. Add no implementation change and no dependency.
Files it may change: src/lib.rs, src/float.rs, the doc comments of src/*.rs, docs/sverif/report.md.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given VERSION and Float, when `cargo test --doc --offline` runs, then each has a compiling example.
2. Given each public function, when its doc is read, then it states the f32 arithmetic policy, its domain and its units.
3. Given docs/sverif/report.md, when it is read, then D6.4 and D6.5 are yes with this evidence.

KEY_TAIL: SVERIF-FIX-R2-3-CAPI-REPLAY-GAPS
TITLE: Replay 19 later functions in the C binding tests
SIZE: m
DEPENDS_ON: none
TEXT:
F1 binding detail, F3: capi/tests/replay.rs has no value, InvalidInput or NoValue replay for 19 functions (listed in docs/sverif/report.md). No ignored test to turn on.
Files it may change: capi/tests/replay.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given each of the 19 functions, when the C replay runs, then generated rows match bit for bit in both types.
2. Given an invalid input row for each, when replayed, then the named error status is returned.
3. Given docs/sverif/report.md, when it is read, then D5.1 to D5.3 are yes or SKIPPED with a reason.
