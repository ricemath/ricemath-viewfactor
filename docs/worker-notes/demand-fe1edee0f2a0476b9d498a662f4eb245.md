# VIEWF-FINISH-RELEASE-FAULTS notes
- Cause: tests `use` the module at compile time, which loads the C library and dies without it.
- Plan: skip helper in perl/t/lib/Replay.pm (a new file would need perl/MANIFEST, out of scope); require at runtime; add no-library tarball run to tools/gate.sh.
- Tarball make test verified with and without the library; running tools/gate.sh.
