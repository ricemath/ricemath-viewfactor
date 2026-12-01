# VIEWF-FIXTURES-1-GENERATOR-DENSITY-OPTION
Plan: add --density K / --out to tools/oracle/gen_fixtures.py: refine GRID rows (midpoints, today's rows kept),
scale route S row counts by K, write to --out only for K > 1; README two sentences; update MANIFEST sha.
Why: off-gate long checks need denser fixtures. Open: system python has no mpmath; looking for an environment.
- implemented option and README; uv-cache packages via PYTHONPATH; next: default run + dense run
