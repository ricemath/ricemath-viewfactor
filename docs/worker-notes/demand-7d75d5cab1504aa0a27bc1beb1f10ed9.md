Repair the reported Python number-form typing findings without changing dispatch behavior.
Read repository and Python rules, then adjust annotations and runtime narrowing.
Run focused Python tests, generation checks, and applicable lint commands; leave the full gate to the factory.
Typing repair now uses TypeGuard for optional NumPy scalars and sequences, callable checks for exports, and typed test callbacks. Focused checks are running.
Focused pyright, refurb, Ruff, public verifytypes (100%), generation, lint standard, cargo fmt and workspace clippy all pass. mw-test currently chooses Cargo for Python test paths; checking its runner options before retrying.
mw-test is configured for Cargo in this repository and cannot run the Python paths. Running the exact focused pytest commands from the project gate instead; assistant checks and workspace clippy passed.
Number forms plus native fixture replay passed: 294 tests, 1 skipped in 1.09 seconds. Compiled-backend tests and fresh wheel validation are next; no full gate was run.
