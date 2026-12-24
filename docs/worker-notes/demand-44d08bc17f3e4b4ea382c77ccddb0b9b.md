Start: survey excel/ and excel-xll/ for _U additions; check whether done already.
Plan: generator tools/gen_excel_uncertain.mjs -> excel/src/functions_u.ts (wasm records); extend addin.mjs for Cells result; then XLL (C) via capi _propagate; docs; tests.
Add-in: table-driven _U via excel/src/uncertain.ts + addin.mjs metadata; next typecheck, tests, XLL
Add-in done + docs/excel.md section; now XLL _U via rm_viewfactor_*_u
XLL C code written; building with mingw per gate
- 2026-12-24T15:34:21Z launcher: no commit for 61 s; 692 s elapsed. Files changed so far: docs/excel-xll.md, docs/excel.md, docs/worker-notes/demand-44d08bc17f3e4b4ea382c77ccddb0b9b.md, excel-xll/src/udf_u_list.h, excel-xll/src/xll.c, excel-xll/src/xll_abi.h, excel-xll/tests/docs.c, excel-xll/tests/harness.c, excel-xll/tests/harness.h, excel-xll/tests/uncertain.c, excel/generated/functions.json, excel/src/engine.ts.
XLL green (wine harness 0 failures, tidy ok). Remaining: changelog, functions.md, scope doc, gate parts (check_pages, excel tests)
All Excel+XLL checks green; running tools/gate.sh in background
- 2026-12-24T15:37:53Z launcher: no commit for 60 s; 904 s elapsed. Files changed so far: CHANGELOG.md, docs/excel-xll.md, docs/excel.md, docs/pages/functions.md, docs/worker-notes/demand-44d08bc17f3e4b4ea382c77ccddb0b9b.md, excel-xll/src/udf_u_list.h, excel-xll/src/xll.c, excel-xll/src/xll_abi.h, excel-xll/tests/docs.c, excel-xll/tests/harness.c, excel-xll/tests/harness.h, excel-xll/tests/uncertain.c.
- 2026-12-24T15:38:54Z launcher: no commit for 60 s; 965 s elapsed. Files changed so far: CHANGELOG.md, docs/excel-xll.md, docs/excel.md, docs/pages/functions.md, docs/worker-notes/demand-44d08bc17f3e4b4ea382c77ccddb0b9b.md, excel-xll/src/udf_u_list.h, excel-xll/src/xll.c, excel-xll/src/xll_abi.h, excel-xll/tests/docs.c, excel-xll/tests/harness.c, excel-xll/tests/harness.h, excel-xll/tests/uncertain.c.
