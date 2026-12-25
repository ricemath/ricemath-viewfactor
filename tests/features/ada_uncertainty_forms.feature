Feature: AdaUncertaintyForms
  Proved by tests/ada_uncertainty_forms.rs (this project has no pytest) and by the Ada tests run by tools/gate.sh.

  Scenario: one function has an Ada form and one has none
    Given a temporary C header with an uncertainty form for two functions and a temporary ada directory with a form for only one
    When the check program runs on them
    Then it prints only the name of the other function
    # tests/ada_uncertainty_forms.rs: missing_function_is_printed

  Scenario: the f32 and f64 forms count as one function
    Given a temporary C header where one function has an _f32 and an _f64 uncertainty form
    When the check program runs
    Then it counts them as one function
    # tests/ada_uncertainty_forms.rs: f32_and_f64_count_once

  Scenario: the first half of the missing list is written
    Given the list of missing functions from before the change
    When the check program runs on the repository after the change
    Then no function from the first half of that list is printed, except one reported with a technical reason
    # tests/ada_uncertainty_forms.rs: first_half_is_written

  Scenario: no function remains
    Given the C header and ada/ after the change
    When the check program runs on the repository
    Then it prints no function
    # tests/ada_uncertainty_forms.rs: no_function_remains

  Scenario: the Ada tests compare each new form with the reference data
    Given tests/data/uncertain_reference.tsv
    When the Ada tests call each added form
    Then the standard deviation and the gradient agree within 1e-12 and the plain value has the same bits
    # ada/tests/uncertain_tests.adb: Reference_Table, run by tools/gate.sh

