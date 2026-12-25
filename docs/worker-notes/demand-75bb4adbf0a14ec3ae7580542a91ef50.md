Start: find failing test (3 pass 1 fail) in ada-2 uncertain tests; fix.
Cause: Ada lacks uncertain Perpendicular_Rectangles_Offset(Measured_Rect...). Adding dual version in offset_rectangles .ads/.adb + uncertain_tests case.
Done: Ada perp offset uncertain form added; 4/4 rust tests + 38 Ada tests pass.
