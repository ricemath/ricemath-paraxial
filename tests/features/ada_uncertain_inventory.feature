Feature: The Ada uncertainty coverage tool

  Scenario: Inventory lists each function once
    Given a sample C header with a _u form, a _propagate form and an _f32 form
    When tools/ada_uncertain_coverage.py reads it
    Then it lists each function one time and counts the _f32 form with its f64 form

  Scenario: Missing function is reported
    Given a sample Ada tree that does not have one of the listed functions
    When the tool runs
    Then it prints the name of that function and its exit code is not 0

  Scenario: First half is complete
    Given the real capi/include/ and ada/
    When the tool runs with --half first
    Then its exit code is 0 and each function of the first half has an Ada form or a reason
