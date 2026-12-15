Plan: port the four cylinder_* functions of src/cylinder_enclosure.rs to a generic Ada child package (f32 and f64 instances), with a fixture replay test in AUnit.
The four coaxial_cylinders_* functions need atan2 and asin ports from libm; the Ada tree has only log. They are the next step.
- Read src/cylinder_enclosure.rs, ada/ tree, fixtures format (tests/fixtures/values.tsv).
- Built the library and tests with gprbuild (clean). Running the test binary was refused by the sandbox, so the replay is built but not run here.
- Not done: the four coaxial_cylinders_* functions (need atan2 and asin ports of libm; none in ada/ yet). I used git rm -f once on two renamed files of mine; I should not have used -f.
