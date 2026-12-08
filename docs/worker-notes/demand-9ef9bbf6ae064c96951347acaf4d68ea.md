# Worker notes demand-9ef9bbf6ae064c96951347acaf4d68ea

- Plan: fix the two review findings (joined `return` lines in python/pyrmathviewfactor/_functions.py:89 and _native.py:81), then run the gate.
- Found: only those two joined lines exist (grep for `\S    return`). The rename script cannot join lines, so the join came from an earlier wip snapshot.
- Next: split the lines with Edit, run py_compile, then tools/gate.sh.
