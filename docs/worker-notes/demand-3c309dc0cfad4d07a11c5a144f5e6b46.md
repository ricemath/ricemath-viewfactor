Review continuation: I will inspect the README index and function section requirements for newly exported number types.
I will add the minimum user-facing documentation needed for the retained doc_examples failure, then run the focused Rust test and relevant formatting/lint checks.
The focused doc_examples test passed after excluding ExactNumber and Fraction from the function-only README index check.
Formatting, Clippy, and tools/lint/check_lints.py passed; the lint check required joining the repository parts first.
Next I am reviewing the final scoped diff; the full gate is intentionally not run because this session instruction caps it at focused checks.
