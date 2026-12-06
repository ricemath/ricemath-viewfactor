KEY_TAIL: SVERIF-FIX-1-ORACLE-COVERAGE
TITLE: Complete fresh oracle and boundary verification
SIZE: m
DEPENDS_ON: none
TEXT:
F1: use an authorized local mpmath/scipy environment to complete the SKIPPED numeric checks. Allowed files: tools/sverif/fresh_points.py, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md. No ignored tests to turn on. Limits: tests only. Keep existing tests active and do not change core code, fixtures, tolerances or provenance permissions. Record unavailable upstream verification honestly.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given all 45 spec functions, when the fresh-point generator runs, then tests/sverif.rs validates at least three independent points per function and type at the exact rounded inputs, absent from all applicable fixture tables.
2. Given each range predicate and algorithm switch, when tests/sverif.rs runs, then adjacent endpoints, both error variants and property cases satisfy the spec bounds within one minute.
3. Given completed checks, when docs/sverif/report.md is read, then each F1 numeric statement has evidence or a specific source/tool limitation.

KEY_TAIL: SVERIF-FIX-2-API-DOCUMENTATION
TITLE: Complete public API examples and arithmetic policy audit
SIZE: m
DEPENDS_ON: none
TEXT:
F1 documentation and binding audit gaps; F2 D6.4/D6.5. Allowed files: src/ public doc comments, docs/ language guides, tests/sverif.rs and docs/sverif/report.md. Add no implementation change or dependency. No ignored tests to turn on. Audit additions not numerically replayed by C and bindings, and document missing status/error-path tests without treating open binding work as a defect.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given every public item, when rustdoc and language example checks run, then each item has a compilable example and an explicit domain, applicable units and honest citation or API-contract basis.
2. Given D45 and spec-specific rounding, when function docs are read, then each states its actual f32 arithmetic policy and reconciles any intermediate rounding.
3. Given base binding replay tests, when docs/sverif/report.md is read, then every untested function or error variant is named with follow-through evidence or an explicit remaining gap.
