I will continue the existing lint implementation and resolve the retained review failures.
I will inspect the repository rules, lint script, and focused regression tests first.
I will preserve lint strength and test the repository and unpacked-crate behavior.
I will run focused checks and the standalone all-language lint; the factory owns the whole gate run.
Reproduced the stale Ada GNATcheck assertion; moved coverage to the shared lint script test instead of duplicating the lint command.
The seven lint-script tests and six Ada gate regression tests pass; all-language lint and unpacked-crate verification are running.
Unpacked-crate lint tests pass (seven expected skips); focused Clippy passes. Rust formatting was corrected and is being checked again.
The final focused Rust and Ada regression runs pass; the all-language lint has passed through MATLAB and is finishing Excel.
Finished: all 12 languages pass sh tools/lint.sh --all; seven lint-script tests, six Ada gate tests, packaged-crate tests, formatting, and focused Clippy pass. The whole gate remains for the factory as required.
