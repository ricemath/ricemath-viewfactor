Feature: Python functions accept numbers with nominal and std_dev
  Proved by python/tests/test_uncertain.py.

  Scenario: reference rows
    Given a test object with nominal and std_dev for each input
    When the function runs
    Then the value has the bits of the plain result and std_dev equals the row of tests/data/uncertain_reference.tsv
    # test_reference_rows

  Scenario: x - x
    Given one uncertain input used in two calls
    When the results are subtracted
    Then the std_dev is that of the combined derivative
    # test_correlation_kept
