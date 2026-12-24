Start: survey excel/ and excel-xll/ for _U additions; check whether done already.
Plan: generator tools/gen_excel_uncertain.mjs -> excel/src/functions_u.ts (wasm records); extend addin.mjs for Cells result; then XLL (C) via capi _propagate; docs; tests.
Add-in: table-driven _U via excel/src/uncertain.ts + addin.mjs metadata; next typecheck, tests, XLL
Add-in done + docs/excel.md section; now XLL _U via rm_viewfactor_*_u
XLL C code written; building with mingw per gate
