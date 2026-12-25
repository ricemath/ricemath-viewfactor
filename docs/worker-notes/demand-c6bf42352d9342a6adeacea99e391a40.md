Plan: port polygon_view_factor to Go first (native translate of src/polygon.rs), then Ada, then wasm/JS, then Excel.
Why: the task lists them in that order; commit after each language.
Docs, CHANGELOG and the note in docs/expansion come last for each finished language.
Go port and tests pass (go test ./... ok). Next: Ada.
Ada port, tests and docs/ada.md pass (ada/tests/run.sh 40 ok). Next: wasm/JS.
wasm: fn 50 polygon_view_factor in wasm/src/lib.rs, JS polygonViewFactor, wasm/tests/polygon.mjs pass. Next: wasm docs, Excel, functions.md, CHANGELOG, note.
