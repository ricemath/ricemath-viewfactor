I will inspect the Python bindings and number-form generators against the fixed work packet.
I will preserve the existing plain API and use the shared table for dispatch coverage.
I will run focused Python, generator, assistant and lint checks; the full gate is reserved for the factory.

Implemented generated dispatch metadata and checked integer conversions; building the C backend for the initial failing tests.
Focused table-driven tests now cover 244 cases; fixing documentation coverage and checking the existing Python suite next.
The 244 number-form tests pass; full Python fixture replay, public type checks and requested lint checks are running.
Public type completeness is 100% and lint standard v1 passes. Assistant examples exposed integer-only structures; they now retain checked plain conversions, preserving existing calls.
Added direct C ratio comparisons for every supported scalar form and a check that integer input arrays preserve caller output buffers.
All 552 existing and new ctypes Python checks pass (21 backend-specific skips); 291 form checks now also compare scalar results directly with the C ratio ABI.
Compiled-backend parity passes all 24 checks; built the wheel offline and started the installed-wheel check and replay.
Installed-wheel dispatch uses the compiled module from site-packages; checking final fixture replay and all affected Python tests.
Installed wheel passes 294 replay/form checks. The new large-integer test fails on the base initializer (DID NOT RAISE), confirming it detects the original rounding bug.
Final review extended the same f32 selection to supported NumPy array inputs, while keeping NumPy optional. Running its focused regression before final verification.
