I will inspect the repository plan, install instructions, and gate conventions.
I will remove stale registry release numbers from install guidance while preserving required command tags and language minimums.
I will add a focused gate check that rejects versioned pip/npm install lines, then run the project gate.
I found registry-version status text in the main README, Go and WebAssembly pages, and shared Excel, MATLAB, and Perl docs.
The first patch had an empty-hunk error and changed nothing; I applied the documentation edits successfully afterward.
I added a checker for pinned pip/npm commands and wired it into the gate; next I am checking remaining matches and running the focused check.
The first full gate run reached lint standard v1 and flagged a missing docstring on the new checker function.
I added the required docstring; next I am rerunning the full gate.
The repeated lint failure came from two additional public functions in the checker, not its module docstring.
I added docstrings to both functions; next I am running lint and the gate to completion.
- 2026-12-27T02:49:18Z launcher: no commit for 60 s; 305 s elapsed. Files changed so far: README.md, docs/excel.md, docs/matlab.md, docs/perl.md, docs/worker-notes/demand-7bddca0b59ca45d8a44f29b0aa5e84e7.md, go/README.md, tools/check_install_versions.py, tools/gate.sh, wasm/js/README.md.
- 2026-12-27T02:50:19Z launcher: no commit for 60 s; 366 s elapsed. Files changed so far: README.md, docs/excel.md, docs/matlab.md, docs/perl.md, docs/worker-notes/demand-7bddca0b59ca45d8a44f29b0aa5e84e7.md, go/README.md, tools/check_install_versions.py, tools/gate.sh, wasm/js/README.md.
- 2026-12-27T02:51:19Z launcher: no commit for 60 s; 426 s elapsed. Files changed so far: README.md, docs/excel.md, docs/matlab.md, docs/perl.md, docs/worker-notes/demand-7bddca0b59ca45d8a44f29b0aa5e84e7.md, go/README.md, tools/check_install_versions.py, tools/gate.sh, wasm/js/README.md.
- 2026-12-27T02:52:20Z launcher: no commit for 60 s; 487 s elapsed. Files changed so far: README.md, docs/excel.md, docs/matlab.md, docs/perl.md, docs/worker-notes/demand-7bddca0b59ca45d8a44f29b0aa5e84e7.md, go/README.md, tools/check_install_versions.py, tools/gate.sh, wasm/js/README.md.
- 2026-12-27T02:53:21Z launcher: no commit for 60 s; 548 s elapsed. Files changed so far: README.md, docs/excel.md, docs/matlab.md, docs/perl.md, docs/worker-notes/demand-7bddca0b59ca45d8a44f29b0aa5e84e7.md, go/README.md, tools/check_install_versions.py, tools/gate.sh, wasm/js/README.md.
- 2026-12-27T02:54:22Z launcher: no commit for 60 s; 609 s elapsed. Files changed so far: README.md, docs/excel.md, docs/matlab.md, docs/perl.md, docs/worker-notes/demand-7bddca0b59ca45d8a44f29b0aa5e84e7.md, go/README.md, tools/check_install_versions.py, tools/gate.sh, wasm/js/README.md.
- 2026-12-27T02:55:23Z launcher: no commit for 60 s; 670 s elapsed. Files changed so far: README.md, docs/excel.md, docs/matlab.md, docs/perl.md, docs/worker-notes/demand-7bddca0b59ca45d8a44f29b0aa5e84e7.md, go/README.md, tools/check_install_versions.py, tools/gate.sh, wasm/js/README.md.
The final full gate passed the new install check and preceding project checks, then stopped at Go staticcheck because its cache path under /home/kevin/.cache/staticcheck is read-only.
The launcher ended the gate process before GATE GREEN; I am doing a final diff and focused-check verification now.
