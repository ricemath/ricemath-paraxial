Feature: Ada uncertain forms for the C function names a to m

  Scenario: Forms a to m present
    Given the real capi/include/ and ada/
    When tools/ada_uncertain_coverage.py runs with no --half option
    Then it prints no missing name whose first letter is a to m

  Scenario: Forms a to m match reference
    Given each new Ada form for a name a to m
    When the Ada check runs it on the rows of tests/data/uncertain_reference.tsv
    Then the value and the uncertainty agree with the reference

  Scenario: All forms present
    Given the real capi/include/ and ada/
    When tools/ada_uncertain_coverage.py runs with no --half option
    Then it prints no missing name and exits 0

  Scenario: Forms n to z match reference
    Given each new Ada form for a name n to z
    When the Ada check runs it on the rows of tests/data/uncertain_reference.tsv
    Then the value and the uncertainty agree with the reference

  Scenario: Plain calls unchanged
    Given the plain Ada call of each function that got a new form
    When the Ada check calls it with the reference inputs
    Then the signature, the result bits and the errors are the same as before the change

  Scenario: Exception list has reasons only
    Given the exception list of tools/ada_uncertain_coverage.py
    When the test reads it
    Then each entry has a reason and no reason is "not written yet"
