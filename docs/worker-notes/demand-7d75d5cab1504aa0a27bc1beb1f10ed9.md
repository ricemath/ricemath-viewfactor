Repair the reported Python number-form typing findings without changing dispatch behavior.
Read repository and Python rules, then adjust annotations and runtime narrowing.
Run focused Python tests, generation checks, and applicable lint commands; leave the full gate to the factory.
Typing repair now uses TypeGuard for optional NumPy scalars and sequences, callable checks for exports, and typed test callbacks. Focused checks are running.
Focused pyright, refurb, Ruff, public verifytypes (100%), generation, lint standard, cargo fmt and workspace clippy all pass. mw-test currently chooses Cargo for Python test paths; checking its runner options before retrying.
mw-test is configured for Cargo in this repository and cannot run the Python paths. Running the exact focused pytest commands from the project gate instead; assistant checks and workspace clippy passed.
Number forms plus native fixture replay passed: 294 tests, 1 skipped in 1.09 seconds. Compiled-backend tests and fresh wheel validation are next; no full gate was run.
Compiled-backend focused tests passed: 316 in 2.36 seconds. The replay skip is the backend-selection assertion when no backend was forced. A fresh abi3 wheel built offline successfully.
Final typing and refurb rerun passed with zero findings; generator checks, language coverage, assistant checks, Ruff, lint standard, fmt and workspace clippy passed. Finishing the isolated installed-wheel replay; full gate remains assigned to factory.
Complete: installed-wheel backend/location/bit checks passed and installed-wheel fixture replay passed all 3 tests. Reported typing findings are fixed; focused checks passed; full gate was intentionally not run, per session instructions.
