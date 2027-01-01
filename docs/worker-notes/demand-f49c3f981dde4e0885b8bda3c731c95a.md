I will fix the reported FURB115 finding in the exact-number self-test.
I will preserve the existing checker, scope, and gate integration.
I will run the self-test, scoped check, and focused Python lint checks.
The full gate is reserved for the factory under this session's instructions.
Replaced the empty-list comparison with `not check_text(...)` to address FURB115; no checker behavior changed.
Self-test, scoped check, configured Ruff, Refurb, CLI rejection/replacement checks, scope and gate-fragment checks all passed. The installed Ruff does not recognize FURB115 as a selector; standalone Refurb passed.
Finished the requested repair; full gate remains for the factory, as required. No library source, test, or lint settings changed.
