Plan: extend capi/tests/replay.rs to the 19 later functions using fixture rows; then update report.md D5.
Approach: tests/data/*.tsv hold generated rows for the 19 later functions (values + InvalidInput + NoValue). Add a second replay in capi/tests/replay.rs over those files, both types, comparing C bits/codes/details with the core.
Done: replay test for 19 fns passes, clippy clean; report.md updated. Gate not run in full (Wine blocked per report).
