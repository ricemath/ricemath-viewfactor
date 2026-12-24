Feature: R functions accept objects of the S3 class uncertain
  Proved by tests/r_uncertain.rs (r_scenarios_pass) with tests/r/uncertain_test.R.

  Scenario: reference rows
    Given an object of class uncertain for each input
    When the function runs
    Then the value has the bits of the plain result and std_dev equals the row of tests/data/uncertain_reference.tsv

  Scenario: x - x
    Given one uncertain input used in two calls
    When the results are subtracted
    Then the std_dev is that of the combined derivative and not that of independent values
