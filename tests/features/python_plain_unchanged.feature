Feature: Python plain calls stay as they were
  Proved by python/tests/test_uncertain.py (pytest; this project has no pytest-bdd step modules).

  Scenario: plain numbers and no uncertainty library
    Given plain numbers
    When a function runs after the package is imported
    Then pyrmathuncertain is not in sys.modules and the type error for a bad argument is unchanged
    # test_plain_unchanged
