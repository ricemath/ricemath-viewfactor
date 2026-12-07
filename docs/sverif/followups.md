KEY_TAIL: SVERIF-FIX-R4-1-PUBLIC-ITEM-DOC-AUDIT
TITLE: Audit units, domain and citation basis of each public item
SIZE: m
DEPENDS_ON: none
TEXT:
F1 (D6.1, D6.2, D6.3, D6.6): the item-by-item audit of public types, constants, members and binding docs is not done. No ignored test to turn on. No implementation change.
Files it may change: the doc comments of src/*.rs, docs/sverif/report.md.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given each public function, type and constant, when its doc is read, then it states units (dimensionless, heat flow, length or area) and its valid domain and errors.
2. Given each public item, when its doc is read, then it has a citation that was read or an explicit derived or API-contract basis.
3. Given `cargo test --doc --offline`, when it runs, then all examples pass.
4. Given docs/sverif/report.md, when it is read, then D6.1, D6.2, D6.3 and D6.6 are yes with the audit list or SKIPPED with a named reason.

KEY_TAIL: SVERIF-FIX-R4-2-SPEC-VALIDATION-COVERAGE
TITLE: Map O, X and P coverage of each spec to its test
SIZE: m
DEPENDS_ON: none
TEXT:
F1 (D7.5): the per-spec audit of O replay, X disposition and P property coverage in each named test file is not done. No ignored test to turn on.
Files it may change: tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given each of the 18 specs, when its validation section is read, then the report names the test that replays O, the X disposition and the tests for each P.
2. Given a spec with X unavailable, when the report is read, then it says so and names no upstream comparison.
3. Given `cargo test --offline --test sverif`, when it runs, then every test passes in under one minute.

KEY_TAIL: SVERIF-FIX-R4-3-UPSTREAM-DOC-INVENTORY
TITLE: Classify upstream public functions from their documentation
SIZE: m
DEPENDS_ON: none
TEXT:
F1 (D1.23): no inventory of upstream public view-factor functions exists. PROVENANCE.md permits documentation, not source. No ignored test to turn on.
Files it may change: docs/sverif/report.md.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the permitted upstream documentation, when it is read, then each public view-factor function is classified as scoped, deferred with the PLAN reason, or unavailable.
2. Given docs/sverif/report.md, when it is read, then D1.23 is yes with the list or SKIPPED with a named reason.
