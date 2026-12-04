Continue the existing gate prerequisite implementation and resolve the retained review failures.
Read PLAN.md and AGENTS.md before changing code; preserve the planned gate behavior.
Inspect the JavaScript lint regression and Windows XLL loading failure, then apply the smallest fixes.
Run focused regression tests and tools/gate.sh, recording outcomes here.
The source head already replaces the obsolete JavaScript skip test; all 37 prerequisite tests pass. Investigating the XLL loader with a focused cross-build before the full gate.
Added a failing regression for the relative XLL load path and changed the Wine invocation to pass the absolute XLL path. Focused Rust lint tests pass; full gate is running.
