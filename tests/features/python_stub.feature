Feature: Stub overloads
  Proved by python/tests/test_part1.py::test_public_api and python/tests/test_uncertain.py::test_stub_overloads.

  Scenario: plain signature first
    Given python/pyrmathviewfactor/__init__.pyi
    When it is read
    Then the plain signature is first and an overload for uncertain numbers follows
