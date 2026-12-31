I will continue the existing lint implementation and resolve the retained review failures.
I will inspect the repository rules, lint script, and focused regression tests first.
I will preserve lint strength and test the repository and unpacked-crate behavior.
I will run focused checks and the standalone all-language lint; the factory owns the whole gate run.
Reproduced the stale Ada GNATcheck assertion; moved coverage to the shared lint script test instead of duplicating the lint command.
