This attempt fixes the reported 400-line addition budget failure.
I will preserve the four Go APIs and fixture coverage while consolidating repeated test code.
I will run the focused Go tests and the project gate after the reduction.
Shared all four fixture replays and reused the existing fatal-check helper; retained every Rust property-test port.
Removed the extra validation-order test, whose invalid-coordinate cases remain covered by generated error rows.
