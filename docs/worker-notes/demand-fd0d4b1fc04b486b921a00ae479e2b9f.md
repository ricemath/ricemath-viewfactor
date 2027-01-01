I will read the repository plan and independent verification findings before changing code.
I will close remaining findings with reproducible focused tests and documented evidence.
I will preserve generated-file provenance and use the relevant generators.
The full gate is reserved for the factory; this run will execute focused checks.
The latest recheck leaves documentation and route-audit findings; I added failing audit regressions before editing the documentation, including the later polygon spec.
The initial mw-test file-only invocation produced invalid cargo arguments; retrying with an explicit focused cargo command. The audit also found stale binding counts and ambiguous primitive-domain wording.
Updated Float domains and exceptional results, Rect coordinate validation/units, and Error contract examples. Both mw-test forms incorrectly appended unrelated Python paths; checking its supported command interface before running the regressions.
Using mw-test --full prevents inappropriate Python affected-test selection. Added the 19-spec O/X/P matrix with actual test names and honest missing-X and reverse-strip coverage limitations; the upstream inventory remains source-limited.
- 2027-01-01T02:48:33Z launcher: no commit for 61 s; 359 s elapsed. Files changed so far: CHANGELOG.d/lint-exceptions.md, docs/sverif/report.md, docs/worker-notes/demand-fd0d4b1fc04b486b921a00ae479e2b9f.md, src/cones.rs, src/error.rs, src/float.rs, src/offset_rectangles.rs, src/uncertain.rs, tests/sverif_audit.rs, tests/uncertain_lint.rs, tools/lint/baseline.d/lint-exceptions.txt.
The focused audit regressions pass. Added the 45-function domain inventory, helper/member audit, shared binding contracts and historical release-scope clarification; source restrictions and reverse-strip coverage remain explicitly disclosed.
All 18 numerical module targets pass; 112 doctests pass. The documentation-link test needs the gate's generated bibliography pages, and rustfmt found only formatting in the new audit test; generating pages and formatting before rerun.
The command wrapper shortened a captured base source during the regression proof, causing a temporary syntax failure; all repaired files were restored in finally. Retrying only base doc prefixes while preserving implementation, then rerunning clippy sequentially.
Both regressions now fail on base documentation and the repaired files are restored. Moved them into the existing repository-only doc_examples target so packaged-crate tests never require unshipped specs/reports.
The repository documentation target (14 tests), SVERIF (12), and offset rectangles (8) pass. Clippy requested assert_ne! for an empty-cell assertion; fixed it without adding a lint exception. Final C replay and no_std checks are running.

C replay passes all four tests; default and no_std doctests each pass 112, and no_std library tests pass 67. Finishing the repaired documentation's final regression/lint rerun and recording factory-only gate status.
Final record: all repair code, documentation and regressions are written; focused numerical, C replay, doctest, no_std and static checks pass. Source-unavailable and reverse-strip limitations are documented honestly; the factory must confirm the current-head full gate.
Final checks finished successfully. Base-relative git diff --check flags only inherited generated number-form TSV trailing empty columns; preserved their schema and did not change dependency work. No full gate, publish or git write was run.
