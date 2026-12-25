Plan: port polygon_view_factor to Go first (native translate of src/polygon.rs), then Ada, then wasm/JS, then Excel.
Why: the task lists them in that order; commit after each language.
Docs, CHANGELOG and the note in docs/expansion come last for each finished language.
Go port and tests pass (go test ./... ok). Next: Ada.
