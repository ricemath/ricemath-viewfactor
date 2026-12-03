Review failure: gate step `perl -c` died because FFI/Platypus.pm is not installed, while the prove step skips by design.
Fix: FFI.pm loads FFI::Platypus and its Record classes lazily inside create(), so `perl -c` passes without the module.
The part 3 functions and perl/t/03-part3.t were already committed (c03afe3); no change to them.
Not run: gate (perl -M commands need approval here).
- 2026-12-03T14:50:47Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-2af859c7e7e142a0ba43e1b0fab7e3aa.md, perl/lib/Math/RiceMath/Viewfactor/FFI.pm.
