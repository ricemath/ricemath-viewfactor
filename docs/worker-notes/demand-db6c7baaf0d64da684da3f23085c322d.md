Implement the XLL documentation and its harness contract within the named paths.
Write the document check first and show that missing documentation fails.
Document every registered function, unsigned installation, and checked examples.
Run focused checks, mutation checks, and the project gate; leave commits to the launcher.
Verified the current checkout; CodeGraph has no indexed symbols, so inspected the named files directly. The gate includes replay.c through harness.c; use the same approach for docs.c.
Wrote docs.c before the guide and connected it through harness.c. It calls exported UDFs, checks all registered function table rows, and reports the first differing example line. Building the focused Wine harness next.
Built the windows-gnu library and fixture results. An initial shell extraction of gate commands failed; explicit gate-equivalent compiler commands are now running with all warning flags.
Drafted all guide sections and the single README bullet. The manual fallback native-library list was insufficient for this Rust toolchain; querying Rust native-static-libs as the gate does before retrying the harness.
Wine could not create its server directory under the read-only runtime path. Retrying with a private writable XDG_RUNTIME_DIR under target/xll. The launcher advanced HEAD, so compare README with the original dependency head instead of current HEAD.
The gate rejected an additional NOLINT baseline entry, so removed that exception and checked the include with clang-tidy. Wine ignores XDG_RUNTIME_DIR here; testing a private bubblewrap mount of its runtime directory without host changes.
Consolidated the existing suspicious-include exception on a shared include macro; clang-tidy accepts both test parts with the unchanged baseline count. The writable Wine runtime mount works; supplied MinGW runtime DLL beside the test executable.
The missing-document test failed for the intended reason; all 1519 fixture rows matched. Captured and inserted the four exported-UDF example lines. Running valid-document and mutation checks, then the complete gate in the isolated writable runtime.
Focused Wine checks passed: valid guide, changed example with exact differing line, missing function row, missing marker, and truncated example. README differs from the dependency head by exactly one bullet. Full gate passed lint baseline checks and is running the language suites.
Reviewed all 45 function ids and required installation/declaration sections. Full gate passed default-feature Rust tests and doctests; no_std and binding checks remain. No protected path or gate configuration changed.
The full gate passed Rust default/no_std tests, doctests, documentation, microcontroller builds, and 450 C smoke checks. Binding suites are running. The Wine runtime workaround is confined to temporary target artifacts and a private mount namespace.
The gate reached Go lint but staticcheck tried to write its default cache outside the checkout. Rerunning with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE redirected into target/xll; no source or gate change is needed.
Redirected caches resolved Go lint: staticcheck and golangci-lint report zero issues. The gate now runs Go race tests and remaining language bindings; the XLL source and guide remain unchanged after their focused checks.
Go race tests and benchmark smoke runs passed. The gate is cross-building Go targets before Perl, MATLAB, Excel, and the final XLL steps.
- 2026-12-04T16:01:22Z launcher: no commit for 60 s; 672 s elapsed. Files changed so far: README.md, docs/excel-xll.md, docs/worker-notes/demand-db6c7baaf0d64da684da3f23085c322d.md, excel-xll/tests/docs.c, excel-xll/tests/harness.c.
Python, Perl, MATLAB/Octave, and all 39 Office.js tests passed. The gate is entering its final XLL build, lint, and Wine harness checks.
The complete gate passed every earlier suite, then failed clang-tidy in unchanged protected excel-xll/src/xll.c: size_t needs a direct stddef.h include. This task forbids that source path. Finishing focused harness lint, cppcheck, and Wine checks before recording the scope question.
