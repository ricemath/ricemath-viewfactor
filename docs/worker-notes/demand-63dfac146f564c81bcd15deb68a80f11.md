Read repository rules and inspect the existing replay helpers and fixture order.
Write the validation report test before adding crate-root exports.
Generate the report through replay, verify negative cases, and run the project gate.
Added the test first: 26 root imports, ordered replay reports, fixture counts, bounds, and exact JSON comparison. Checking the expected compile failure before adding exports.
Confirmed missing root imports fail compilation. Added all exports and generated the report from replay; checking stored report and negative comparison next.
Generated and read all 52 report entries; both focused tests pass in 0.28 seconds. A one-character mutation fails the exact comparison and was restored. Running the full gate.
