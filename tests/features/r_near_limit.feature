Feature: R near_limit warning
  Proved by tests/r_uncertain.rs (r_scenarios_pass), section near limit of tests/r/uncertain_test.R.

  Scenario: nominal +/- 2 std_dev leaves the range
    Given an input whose nominal +/- 2 std_dev leaves its range
    When the function runs
    Then it returns the full result and a warning of class viewfactor_near_limit that names the input
    And a nominal value outside the range is an error as in the plain call
