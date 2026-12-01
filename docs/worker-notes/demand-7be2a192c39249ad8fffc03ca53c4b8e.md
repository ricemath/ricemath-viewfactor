# VIEWF-FIXTURES-1-GENERATOR-DENSITY-OPTION
Plan: add --density K / --out to tools/oracle/gen_fixtures.py: refine GRID rows (midpoints, today's rows kept),
scale route S row counts by K, write to --out only for K > 1; README two sentences; update MANIFEST sha.
Why: off-gate long checks need denser fixtures. Open: system python has no mpmath; looking for an environment.
- implemented option and README; uv-cache packages via PYTHONPATH; next: default run + dense run
- 2026-12-01T18:20:30Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-7be2a192c39249ad8fffc03ca53c4b8e.md, tools/oracle/README.md, tools/oracle/gen_fixtures.py.
- default run: only MANIFEST gen sha changed. dense no-S check: >8000 rows/file, 8 new points dropped; full K=10 run in background; added tests/oracle_density.rs; next: refresh MANIFEST, gate
- 2026-12-01T18:23:30Z launcher: no commit for 60 s; 330 s elapsed. Files changed so far: docs/worker-notes/demand-7be2a192c39249ad8fffc03ca53c4b8e.md, tests/fixtures/MANIFEST, tests/oracle_density.rs, tools/oracle/README.md, tools/oracle/gen_fixtures.py.
- 2026-12-01T18:25:31Z launcher: no commit for 60 s; 451 s elapsed. Files changed so far: docs/worker-notes/demand-7be2a192c39249ad8fffc03ca53c4b8e.md, tests/fixtures/MANIFEST, tests/oracle_density.rs, tools/oracle/README.md, tools/oracle/gen_fixtures.py.
- 2026-12-01T18:26:32Z launcher: no commit for 60 s; 512 s elapsed. Files changed so far: docs/worker-notes/demand-7be2a192c39249ad8fffc03ca53c4b8e.md, tests/fixtures/MANIFEST, tests/oracle_density.rs, tools/oracle/README.md, tools/oracle/gen_fixtures.py.
- 2026-12-01T18:27:32Z launcher: no commit for 60 s; 573 s elapsed. Files changed so far: docs/worker-notes/demand-7be2a192c39249ad8fffc03ca53c4b8e.md, tests/fixtures/MANIFEST, tests/oracle_density.rs, tools/oracle/README.md, tools/oracle/gen_fixtures.py.
- 2026-12-01T18:28:33Z launcher: no commit for 60 s; 633 s elapsed. Files changed so far: docs/worker-notes/demand-7be2a192c39249ad8fffc03ca53c4b8e.md, tests/fixtures/MANIFEST, tests/oracle_density.rs, tools/oracle/README.md, tools/oracle/gen_fixtures.py.
- 2026-12-01T18:29:35Z launcher: no commit for 60 s; 695 s elapsed. Files changed so far: docs/worker-notes/demand-7be2a192c39249ad8fffc03ca53c4b8e.md, tests/fixtures/MANIFEST, tests/oracle_density.rs, tools/oracle/README.md, tools/oracle/gen_fixtures.py.
- 2026-12-01T18:30:35Z launcher: no commit for 60 s; 756 s elapsed. Files changed so far: docs/worker-notes/demand-7be2a192c39249ad8fffc03ca53c4b8e.md, tests/fixtures/MANIFEST, tests/oracle_density.rs, tools/oracle/README.md, tools/oracle/gen_fixtures.py.
- 2026-12-01T18:31:36Z launcher: no commit for 60 s; 816 s elapsed. Files changed so far: docs/worker-notes/demand-7be2a192c39249ad8fffc03ca53c4b8e.md, tests/fixtures/MANIFEST, tests/oracle_density.rs, tools/oracle/README.md, tools/oracle/gen_fixtures.py.
- 2026-12-01T18:32:36Z launcher: no commit for 60 s; 876 s elapsed. Files changed so far: docs/worker-notes/demand-7be2a192c39249ad8fffc03ca53c4b8e.md, tests/fixtures/MANIFEST, tests/oracle_density.rs, tools/oracle/README.md, tools/oracle/gen_fixtures.py.
- 2026-12-01T18:33:37Z launcher: no commit for 60 s; 937 s elapsed. Files changed so far: docs/worker-notes/demand-7be2a192c39249ad8fffc03ca53c4b8e.md, tests/fixtures/MANIFEST, tests/oracle_density.rs, tools/oracle/README.md, tools/oracle/gen_fixtures.py.
- 2026-12-01T18:34:37Z launcher: no commit for 60 s; 997 s elapsed. Files changed so far: docs/worker-notes/demand-7be2a192c39249ad8fffc03ca53c4b8e.md, tests/fixtures/MANIFEST, tests/oracle_density.rs, tools/oracle/README.md, tools/oracle/gen_fixtures.py.
- gate GREEN on committed head; full K=10 run still going after 13 min (25 drops so far); waiting
- DONE: K=10 run exit 0 (8002/8004 rows, 28 new points dropped); default output unchanged; gate GREEN. Finished.
