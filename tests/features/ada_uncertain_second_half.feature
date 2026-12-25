Feature: Ada uncertain forms of the second half of the C functions

  Scenario: All functions are complete
    Given the real capi/include/ and ada/
    When tools/ada_uncertain_coverage.py runs with no --half option
    Then its exit code is 0 and it prints no missing function

  Scenario: Each exception has a reason
    Given the list of functions that cannot have an Ada form
    When the test reads it
    Then each entry names a function that is in the C header and has a reason that is not empty and is not "Not written yet"

  Scenario: New forms agree with the reference
    Given the reference data that the Ada tests use
    When the Ada tests run each new form of the second half
    Then the value, the standard deviation and the gradient agree with the reference

  Scenario: Correlated, seam and near-limit cases
    Given a correlated case, a seam case and a near-limit case for second-half functions
    When the Ada tests run them
    Then the variance includes the correlation and the notes are the same as those of the Rust core

  Scenario: Value bits equal the plain call
    Given the same input values
    When the plain call and the new uncertain form of each second-half function run
    Then the two values have the same bits
