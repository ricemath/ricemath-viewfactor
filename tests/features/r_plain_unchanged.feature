Feature: R plain calls do not change
  Proved by tests/r_uncertain.rs (r_scenarios_pass, description_has_no_new_import) and
  tests/r/uncertain_test.R.

  Scenario: plain numbers
    Given plain numbers
    When each in-scope R function runs
    Then the signature, error messages, return type and result bits are the same as before
    And no package is added to Imports
