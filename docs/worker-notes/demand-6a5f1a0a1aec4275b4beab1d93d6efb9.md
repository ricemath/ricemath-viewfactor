This attempt fixes the reported 400-line addition budget failure.
I will preserve the four Go APIs and fixture coverage while consolidating repeated test code.
I will run the focused Go tests and the project gate after the reduction.
Shared all four fixture replays and reused the existing fatal-check helper; retained every Rust property-test port.
Removed the extra validation-order test, whose invalid-coordinate cases remain covered by generated error rows.
Focused race tests pass, including all 182 main-table rows and 26 perpendicular-offset rows per precision.
The shared corner loop preserves the original 16-corner evaluation order; checking the full gate next.
The first gate reached Go lint; staticcheck could not write its default cache. Rerunning with caches under /tmp.
Complete: 390 Go lines plus 9 required note lines (399 total); all Rust property ports retained, race tests pass, and the full gate ends GATE GREEN.
