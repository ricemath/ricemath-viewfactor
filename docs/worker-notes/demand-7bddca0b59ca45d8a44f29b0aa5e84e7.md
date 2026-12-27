I will inspect the repository plan, install instructions, and gate conventions.
I will remove stale registry release numbers from install guidance while preserving required command tags and language minimums.
I will add a focused gate check that rejects versioned pip/npm install lines, then run the project gate.
I found registry-version status text in the main README, Go and WebAssembly pages, and shared Excel, MATLAB, and Perl docs.
The first patch had an empty-hunk error and changed nothing; I applied the documentation edits successfully afterward.
I added a checker for pinned pip/npm commands and wired it into the gate; next I am checking remaining matches and running the focused check.
