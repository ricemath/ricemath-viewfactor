# Worker notes: demand-aa2fbbbae24744de8e5358d22f33a110

- 2026-12-14T21:56:24Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: go/LICENSE-APACHE, go/LICENSE-MIT, go/NOTICE, go/licence_test.go.
- 21:57 gate running in background; cpan.yml and 00-dist.t check already present; awaiting gate output to find the exit 1 cause.
- 2026-12-14T21:58:25Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: docs/worker-notes/demand-aa2fbbbae24744de8e5358d22f33a110.md, go/LICENSE-APACHE, go/LICENSE-MIT, go/NOTICE, go/licence_test.go.
- 2026-12-14T21:59:26Z launcher: no commit for 60 s; 272 s elapsed. Files changed so far: docs/worker-notes/demand-aa2fbbbae24744de8e5358d22f33a110.md, go/LICENSE-APACHE, go/LICENSE-MIT, go/NOTICE, go/licence_test.go.
- 2026-12-14T22:00:26Z launcher: no commit for 60 s; 332 s elapsed. Files changed so far: docs/worker-notes/demand-aa2fbbbae24744de8e5358d22f33a110.md, go/LICENSE-APACHE, go/LICENSE-MIT, go/NOTICE, go/licence_test.go.
- 22:00 reran gate in background into target/gate.log with real exit code; prove alone fails only on missing FFI env (gate sets PERL5LIB).
- 2026-12-14T22:01:58Z launcher: no commit for 60 s; 424 s elapsed. Files changed so far: docs/worker-notes/demand-aa2fbbbae24744de8e5358d22f33a110.md, go/LICENSE-APACHE, go/LICENSE-MIT, go/NOTICE, go/licence_test.go.
- 2026-12-14T22:02:58Z launcher: no commit for 60 s; 484 s elapsed. Files changed so far: docs/worker-notes/demand-aa2fbbbae24744de8e5358d22f33a110.md, go/LICENSE-APACHE, go/LICENSE-MIT, go/NOTICE, go/licence_test.go.
- 22:03 gate failed only on perltidy diff in perl/t/00-dist.t; reformatted it; rerunning gate.
- 2026-12-14T22:04:29Z launcher: no commit for 60 s; 575 s elapsed. Files changed so far: docs/worker-notes/demand-aa2fbbbae24744de8e5358d22f33a110.md, go/LICENSE-APACHE, go/LICENSE-MIT, go/NOTICE, go/licence_test.go, perl/t/00-dist.t.
- 2026-12-14T22:05:31Z launcher: no commit for 60 s; 637 s elapsed. Files changed so far: docs/worker-notes/demand-aa2fbbbae24744de8e5358d22f33a110.md, go/LICENSE-APACHE, go/LICENSE-MIT, go/NOTICE, go/licence_test.go, perl/t/00-dist.t.
- 2026-12-14T22:07:02Z launcher: no commit for 60 s; 728 s elapsed. Files changed so far: docs/worker-notes/demand-aa2fbbbae24744de8e5358d22f33a110.md, go/LICENSE-APACHE, go/LICENSE-MIT, go/NOTICE, go/licence_test.go, perl/t/00-dist.t.
- 2026-12-14T22:08:03Z launcher: no commit for 60 s; 789 s elapsed. Files changed so far: docs/worker-notes/demand-aa2fbbbae24744de8e5358d22f33a110.md, go/LICENSE-APACHE, go/LICENSE-MIT, go/NOTICE, go/licence_test.go, perl/t/00-dist.t.
- 2026-12-14T22:09:04Z launcher: no commit for 60 s; 850 s elapsed. Files changed so far: docs/worker-notes/demand-aa2fbbbae24744de8e5358d22f33a110.md, go/LICENSE-APACHE, go/LICENSE-MIT, go/NOTICE, go/licence_test.go, perl/t/00-dist.t.
- 2026-12-14T22:10:05Z launcher: no commit for 60 s; 910 s elapsed. Files changed so far: docs/worker-notes/demand-aa2fbbbae24744de8e5358d22f33a110.md, go/LICENSE-APACHE, go/LICENSE-MIT, go/NOTICE, go/licence_test.go, perl/t/00-dist.t.
- 22:10 gate GREEN at ead91e8. Done.
