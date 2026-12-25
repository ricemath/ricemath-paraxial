Feature: The COBOL uncertainty coverage test

  Scenario: Real tree is complete
    Given the real capi/include/ and cobol/
    When the COBOL coverage check runs
    Then it passes and every exempt function has a reason that is not "not written yet"

  Scenario: Removed form is reported
    Given a temporary copy of cobol/ with one -U form removed
    When the COBOL coverage check runs
    Then it fails and names the function
