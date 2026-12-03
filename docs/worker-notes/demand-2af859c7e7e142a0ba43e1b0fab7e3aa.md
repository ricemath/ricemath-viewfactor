Review failure: gate step `perl -c` died because FFI/Platypus.pm is not installed, while the prove step skips by design.
Fix: FFI.pm loads FFI::Platypus and its Record classes lazily inside create(), so `perl -c` passes without the module.
The part 3 functions and perl/t/03-part3.t were already committed (c03afe3); no change to them.
Not run: gate (perl -M commands need approval here).
