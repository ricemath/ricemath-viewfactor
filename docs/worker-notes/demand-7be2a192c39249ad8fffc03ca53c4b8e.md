# Rework: post-check findings
Fix pyright imports (import_module, as in gen_*.py), FURB123, and cut complexity in the density code.
Then check default output is unchanged, refresh MANIFEST sha, run gate.
- 2026-12-01T18:38:20Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-7be2a192c39249ad8fffc03ca53c4b8e.md, tests/fixtures/MANIFEST, tests/oracle_density.rs, tools/oracle/README.md, tools/oracle/gen_fixtures.py.
- 2026-12-01T18:39:20Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: docs/worker-notes/demand-7be2a192c39249ad8fffc03ca53c4b8e.md, tests/fixtures/MANIFEST, tests/oracle_density.rs, tools/oracle/README.md, tools/oracle/gen_fixtures.py.
- 2026-12-01T18:40:20Z launcher: no commit for 60 s; 240 s elapsed. Files changed so far: docs/worker-notes/demand-7be2a192c39249ad8fffc03ca53c4b8e.md, tests/fixtures/MANIFEST, tests/oracle_density.rs, tools/oracle/README.md, tools/oracle/gen_fixtures.py.
- pyright/FURB123/complexity fixed; grids equal to previous head for K=1,3,10; default run changes only the MANIFEST gen sha; next: gate
- DONE: dense K=10 (route S stubbed) 8014/8012 rows; guards reject bad --out; gate GREEN. Finished.
