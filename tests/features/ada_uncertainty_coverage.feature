Feature: AdaUncertaintyCoverage
  Proved by tests/ada_uncertainty_coverage.rs (this project has no pytest). tools/gate.sh runs it with cargo test.

  Scenario: each function with an uncertainty form has one in ada/ or a reason
    Given the C header and ada/ in the repository
    When the coverage test runs
    Then each function with an uncertainty form in the C header has one in ada/ or is in the reasoned list
    # tests/ada_uncertainty_coverage.rs: every_form_is_in_ada_or_listed

  Scenario: a removed form is named
    Given a temporary copy of ada/ with one uncertainty form removed
    When the coverage check runs on the copy
    Then it fails and its message names the removed function
    # tests/ada_uncertainty_coverage.rs: removed_form_is_named

  Scenario: a list entry with no reason fails
    Given a list entry with an empty reason or the reason "Not written yet"
    When the coverage check runs
    Then it fails and names that entry
    # tests/ada_uncertainty_coverage.rs: bad_reason_is_named

  Scenario: the user page names each function and gives both examples
    Given the Ada user page
    When the test reads the page
    Then it finds each function name, one plain call and one call with an uncertainty
    # tests/ada_uncertainty_coverage.rs: user_page_has_each_function_and_both_examples

  Scenario: the generators leave the committed files unchanged
    Given the committed generated files
    When the generators run in check mode
    Then no generated file changes
    # tests/ada_uncertainty_coverage.rs: generators_agree_with_committed_files

  Scenario: the gate runs the coverage test
    Given tools/gate.sh
    When the gate runs cargo test for the workspace
    Then the coverage test is part of it and a failure makes the gate exit with a code that is not 0
    # tests/ada_uncertainty_coverage.rs (all tests), run by the "cargo test" step of tools/gate.sh
