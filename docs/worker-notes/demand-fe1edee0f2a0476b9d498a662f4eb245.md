# VIEWF-FINISH-RELEASE-FAULTS notes
- Cause: tests `use` the module at compile time, which loads the C library and dies without it.
- Plan: skip helper in perl/t/lib/Replay.pm (a new file would need perl/MANIFEST, out of scope); require at runtime; add no-library tarball run to tools/gate.sh.
- Tarball make test verified with and without the library; running tools/gate.sh.
- 2026-12-17T15:24:53Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: docs/worker-notes/demand-fe1edee0f2a0476b9d498a662f4eb245.md, perl/t/00-dist.t, perl/t/01-smoke.t, perl/t/02-part2.t, perl/t/03-part3.t, perl/t/10-replay.t, perl/t/20-docs.t, perl/t/22-pod.t, perl/t/lib/Replay.pm, tools/gate.sh.
- 2026-12-17T15:25:55Z launcher: no commit for 60 s; 243 s elapsed. Files changed so far: docs/worker-notes/demand-fe1edee0f2a0476b9d498a662f4eb245.md, perl/t/00-dist.t, perl/t/01-smoke.t, perl/t/02-part2.t, perl/t/03-part3.t, perl/t/10-replay.t, perl/t/20-docs.t, perl/t/22-pod.t, perl/t/lib/Replay.pm, tools/gate.sh.
- 2026-12-17T15:27:02Z launcher: no commit for 62 s; 309 s elapsed. Files changed so far: docs/worker-notes/demand-fe1edee0f2a0476b9d498a662f4eb245.md, perl/t/00-dist.t, perl/t/01-smoke.t, perl/t/02-part2.t, perl/t/03-part3.t, perl/t/10-replay.t, perl/t/20-docs.t, perl/t/22-pod.t, perl/t/lib/Replay.pm, tools/gate.sh.
