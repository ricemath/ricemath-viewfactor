## Lint script for the other languages (unreleased)

The new script `tools/lint.sh` lints the languages other than Rust and Python in one run. With no argument it takes only the languages that the branch changed; the gate runs it with `--all`. A missing tool is an error.

- Restore the direct Excel strict ESLint gate check and test that a finding stops the step before formatting.
- Use the configured JavaScript tools before system installations in the standalone lint script, matching the gate.
- Use the existing repository guard for lint tests: the crate includes part of `tools/`, but excludes the lint script.
- Move the Ada GNATcheck regression assertion to the shared lint script test, preserving project, rule, and temporary report checks.
