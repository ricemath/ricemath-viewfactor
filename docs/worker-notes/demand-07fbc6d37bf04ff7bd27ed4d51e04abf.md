# VIEWF-REFACTORY-6-FLOAT notes

- Plan: owner decided to keep the cast and its expect. No change to float.rs, lint files or fixtures.
- pytest-bdd does not apply (project rules), so prove the criteria with a small Rust test in tests/.
- Why: clippy, check_lints.py and tools/gate.sh must pass unchanged.
