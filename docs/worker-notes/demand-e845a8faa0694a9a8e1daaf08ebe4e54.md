Plan: add MEX propagate gateway (mex_core.c) + struct path in ricemath_viewfactor_call.m, following the Perl port; tests in matlab/tests; docs. Why: row VIEWF-UNCERTAIN-05 part 3.
- MEX propagate gateway + gen_mex.py done; next: .m struct path, tests, docs
- code + test_uncertain.m pass in Octave; committed. next docs
- docs done, running tools/gate.sh
- 2026-12-24T09:58:42Z launcher: no commit for 60 s; 316 s elapsed. Files changed so far: CHANGELOG.md, docs/matlab.md, docs/pages/functions.md, docs/uncertainty-scope.md, docs/worker-notes/demand-e845a8faa0694a9a8e1daaf08ebe4e54.md, matlab/generated/ricemath_viewfactor_mex_table.h, matlab/src/mex_core.c, matlab/src/ricemath_viewfactor_call.m, matlab/src/ricemath_viewfactor_uncertain.m, matlab/tests/test_uncertain.m, tools/matlab/gen_mex.py, tools/oracle/gen_uncertainty_scope.py.
