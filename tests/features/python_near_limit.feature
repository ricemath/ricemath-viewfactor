Feature: NearLimitWarning
  Proved by python/tests/test_uncertain.py.

  Scenario: input within 2 std_dev of its range
    Given an input whose nominal +/- 2 std_dev leaves its range
    When the function runs
    Then it returns the full result and a NearLimitWarning that names the input
    And a nominal value outside the range raises the error of the plain call
    # test_near_limit_warning
