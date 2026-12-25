Feature: The gate runs the Ada uncertainty coverage test

  Scenario: Full coverage passes
    Given the real capi/include/ and ada/
    When the coverage test runs on the real folders
    Then it passes and each function with an uncertainty form in the C header has one in ada/ or is in the reasoned list

  Scenario: Removed form fails coverage
    Given a temporary copy of the Ada sources with one uncertainty form removed
    When the coverage test runs on the copy
    Then it fails and prints the name of the removed function

  Scenario: Gate stops on lost coverage
    Given tools/gate.sh
    When its coverage step gets a failure from the coverage test
    Then the step gives an exit code that is not 0 and GATE GREEN is not printed
