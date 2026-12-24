Feature: Errors for bad std_dev and arrays
  Proved by python/tests/test_uncertain.py.

  Scenario: bad std_dev or array
    Given a std_dev that is negative, infinite or NaN, or an uncertain number in an array
    When the function runs
    Then the error names std_dev, or a TypeError is raised for the array
    # test_bad_std_dev_and_arrays
