Feature: Seam rules come from the C _propagate functions
  The note of the C call is mapped: near_limit gives a warning (corner: std_dev u + s through the
  scaled gradient); unavailable (jump) raises NoValueError, because every function of this package
  has one output. The C seam rules are proved by capi/tests/propagate.c and tests/uncertain_part3.rs.

  Scenario: jump with one output
    Given a seam within 2 std_dev and a step s larger than 0.01 u
    When the function runs
    Then NoValueError is raised with the reason of the note
