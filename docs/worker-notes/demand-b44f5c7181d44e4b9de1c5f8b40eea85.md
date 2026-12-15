Plan: port the four cylinder_* functions of src/cylinder_enclosure.rs to a generic Ada child package (f32 and f64 instances), with a fixture replay test in AUnit.
The four coaxial_cylinders_* functions need atan2 and asin ports from libm; the Ada tree has only log. They are the next step.
- Read src/cylinder_enclosure.rs, ada/ tree, fixtures format (tests/fixtures/values.tsv).
