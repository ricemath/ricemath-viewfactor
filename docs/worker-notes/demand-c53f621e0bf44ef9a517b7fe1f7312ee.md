I will inspect the cylinder enclosure replay failures and the oracle definitions.
I will distinguish fixture-count assumptions from numerical failures using the denser conditions.
I will make the smallest authorized regression change and preserve existing computed results.
I will run fixture integrity checks, focused Rust tests, and the project gate.
The supplied failures are exact row-count assertions (135 versus 21), not ULP failures; extracted the shared assertion and added a regression for that reported count before changing its behavior.
The oracle command cannot import mpmath in the available Python; no numerical failing input has been identified, so no fixture value or tolerance change is justified.
The new regression first failed with the exact supplied (135, 8, 0) versus (21, 8, 0) message; after the coverage fix, all 11 focused Rust tests pass in 0.04 seconds and fixture integrity passes.
Only tests/cylinder_enclosure.rs changes behavior: both replay functions share a minimum-coverage check; regression cases retain rejection of missing rows and changed error/route counts. Running the full gate next.
The full gate has passed fixture/spec integrity, formatting, clippy, and all language lint stages; workspace tests are compiling. Production source and fixture files remain unchanged, which preserves all base replay result bits.
All workspace and C API Rust tests and 46 doctests passed; the gate continues with no_std tests, documentation, and C build/example checks. The regression tests take less than a second.
Finished: tools/gate.sh exited 0 with final line GATE GREEN, including workspace/no_std tests, microcontroller builds, C smoke checks, and static/shared C examples. No oracle regeneration was needed for the count-only failures; a fresh dense oracle run remains unavailable because Python lacks mpmath. Production arithmetic, tolerances, oracle sources, and fixtures are unchanged.
