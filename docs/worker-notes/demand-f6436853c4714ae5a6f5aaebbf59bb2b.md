Plan: Ada fixture reader (ada/tests), replay helper, then libm ports (log first) with bit tests.
Scope is large (9 libm funcs x 2 types); I do reader+replay+tests first, then ports as budget allows.
Reader, replay, log f64 done and tested; log f32, log1p, expm1, atan, atan2, asin, sin, cos, hypot, sqrt ports still missing.
