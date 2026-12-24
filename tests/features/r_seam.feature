Feature: R seam rules come from the C _propagate functions
  Proved by tests/r_uncertain.rs (r_scenarios_pass), section seam of tests/r/uncertain_test.R.
  The C seam rules (corner: std_dev u + s) are proved by capi/tests/propagate.c and
  tests/uncertain_part3.rs. No in-scope function has a corner.

  Scenario: jump
    Given a seam within 2 std_dev and a step s larger than 0.01 u
    When the field is unavailable
    Then that field is NA and `unavailable` gives the reason
    And a result with no field left is an error
