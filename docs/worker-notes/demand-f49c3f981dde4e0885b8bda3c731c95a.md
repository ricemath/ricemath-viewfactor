Implement the exact-number checker and its in-memory self-tests without changing library sources.
Derive the scope from tracked hand-written Rust files and document any exclusions.
Add the gate fragment, repository rule, and change log entry.
Run the self-test, scoped check, and focused lint checks; leave the full gate to the factory.
The rejection self-test failed against the stub, then passed after implementation; fixed integer suffix handling exposed by the edge cases. The current scan matches the reference exclusions exactly: polygon has 12 refused literals, uncertain has 3. Focused ruff and the scoped check pass.
Added the three-line gate fragment, the two repository-rule lines, the scope documentation, and the change log part. The fragment prints its expected step and both success messages; ruff lint, formatting, and shell syntax checks pass. Next verify command-line failure behavior without touching library files.
