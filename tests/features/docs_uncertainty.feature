Feature: User pages show the plain call first and the uncertain call later
  Proved by tests/docs_uncertainty.rs.

  Scenario: plain call first
    Given python/README.md, docs/python.md and r/README.md
    When the order of the sections is checked
    Then the plain call comes first with no word about uncertainty before the uncertainty section
    # plain_call_comes_first

  Scenario: side by side
    Given the uncertainty section of each page
    When it is read
    Then it shows the plain call and the uncertain call side by side and has the sentence that plain calls do not change
    # section_shows_both_calls

  Scenario: scope and changelog
    Given docs/uncertainty-scope.md and docs/pages/functions.md
    When compared with the in-scope functions
    Then no function is missing and CHANGELOG.md has an entry
    # scope_and_changelog_match
