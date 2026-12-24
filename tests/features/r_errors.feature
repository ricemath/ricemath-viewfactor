Feature: R errors for bad std_dev and arrays
  Proved by tests/r_uncertain.rs (r_scenarios_pass), section errors of tests/r/uncertain_test.R.

  Scenario: bad std_dev or uncertain array
    Given a std_dev that is negative, infinite or NaN, or an uncertain object in an array
    When the function runs
    Then an error names std_dev, or the type error for arrays is raised
