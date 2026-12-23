Feature: Go uncertainty forms: seam rules and full parity with Rust
  The Go tests named in each scenario run in go/ with `go test`; this project has no pytest.

  Scenario: All functions agree with the reference table
    Given the full reference table
    When the Go test TestUncertainReferenceAll in go/uncertain_reference_test.go runs
    Then value, std_dev and gradient agree with every row within the tolerance of the Rust replay test
    And no row is skipped

  Scenario: No in-scope function is left out
    Given the functions that docs/uncertainty-scope.md marks as in scope
    When TestScopeComplete in go/uncertain_scope_test.go runs
    Then each one has a U form and a Propagate form in the Go module
    And the test names each one that is missing

  Scenario: A corner gives the larger side and a warning
    Given a seam within 2 standard deviations and a step s of at most 0.01 u
    When the seam rules run in TestSeamCorner in go/uncertain_seam_test.go
    Then the result has the near_limit warning
    And std_dev equals u + s
    And the variance formula with the reported gradient gives the same std_dev

  Scenario: Slopes of different sides are not mixed
    Given linked inputs and more than one seam near the nominal point
    When the propagation core runs in TestSeamCombinations in go/uncertain_seam_test.go
    Then u is the largest std_dev of all combinations of sides
    And the gradient comes from one combination only

  Scenario: A jump makes the output unavailable
    Given a seam within 2 standard deviations and a step s larger than 0.01 u
    When the seam rules run in TestSeamJump in go/uncertain_seam_test.go
    Then the affected output is NaN with an Err that gives the reason
    And the other outputs are normal
    And a function with one output, or with no output left, returns an error

  Scenario: Go and Rust report the same conditions
    Given each error, warning and unavailable-output case of the Rust tests
    When TestRustParity in go/uncertain_parity_test.go runs the same input
    Then Go gives the same kind for the same input or output
    And errors.As can read each error

  Scenario: The gate is green after the seam rules
    Given the head of this task
    When tools/gate.sh runs
    Then it exits 0 and its last line is GATE GREEN
