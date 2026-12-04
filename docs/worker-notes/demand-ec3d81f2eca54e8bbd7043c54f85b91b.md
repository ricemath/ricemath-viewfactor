Implement the 21 Excel wrappers and bit-exact fixture replay within the named Excel files.
Write replay tests first and confirm they fail before adding wrappers.
Use existing wasm results and generated fixtures; do not alter fixture data or gate configuration.
Run focused Node tests, formatting and lint checks, then the project gate.
Replay tests and fixture readers written first; building wasm and native results to demonstrate missing-wrapper failures.
