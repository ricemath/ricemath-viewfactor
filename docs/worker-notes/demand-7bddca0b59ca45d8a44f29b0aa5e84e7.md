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
