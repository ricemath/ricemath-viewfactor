Implement the authorized XLL ABI, four UDFs, registration harness, and gate steps.
Write the harness before the implementation and verify its initial failure.
Use only own declarations; no network or SDK access.
Run focused XLL checks and the unchanged project gate; record timings and limits.
Harness written first: registration, bit equality, invalid inputs, lifecycle, and registration failure checks.
Initial harness compile failed on missing xll_abi.h as intended. Added own ABI, four wrappers, registration, provenance, and XLL rules.
Strict GCC syntax checks pass. Focused XLL build/lint/Wine steps now running; no existing gate steps changed.
Cross-build passes. clang-tidy requires direct includes and explicit pointer conversions; fixing these without suppressions. Matched Office.js help text.
Strict cross-build succeeds; resolving include-cleaner header-order diagnostics before full gate. Help texts now match Office.js metadata.
Full gate running. ABI header now explicitly exports its Windows and size declarations for include-cleaner.
Addressed cppcheck string bounds and operand alias tracking. Include-cleaner cannot map Windows API providers on this target; added specific documented exceptions.
Full gate stopped at existing Go staticcheck: cache outside checkout is read-only. Rerunning with XDG_CACHE_HOME in target/.
Repository lint baseline forbids new suppression comments; removed them and included Windows provider headers directly. Simplified harness registration checks.
Both C linters now pass with no exceptions. Full gate running with writable cache; focused XLL run will measure fresh Wine prefix.
Missing compiler and Rust target paths each print four SKIPPED lines and GATE GREEN. Wine startup blocked by read-only /run; retrying with writable XDG_RUNTIME_DIR.
Wine cannot start its server: /run/user/1001/wine is read-only even with TMPDIR, XDG_RUNTIME_DIR, and direct wine64/wineserver64. Harness execution and fresh/kept timing remain environment-blocked.
C ABI header is unchanged from 26e0cb236953. Changes total 300 added lines including notes; only authorized source paths changed. Missing-Wine skip behavior also passes.
Excel C API facts: public Microsoft reference, own declarations (owner decision 2026-12-04).
Fresh and kept Wine prefix XLL step seconds cannot be measured: Wine server fails before loading the harness because its runtime directory is read-only.
Final: all requested code and harness tests are written. Full gate passes every preceding step, including strict XLL cross-build, clang-tidy, and cppcheck, then fails only at Wine server startup (/run/user/1001/wine read-only); no GATE GREEN claimed. Harness execution and fresh/kept-prefix timing require a host where Wine can start.
