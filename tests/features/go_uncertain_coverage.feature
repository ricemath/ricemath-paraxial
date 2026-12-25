Feature: The Go uncertainty coverage test

  Scenario: Real header and go/ are covered
    Given the real capi/include/ and go/
    When tools/go_uncertain_coverage.py runs
    Then its exit code is 0 and each function has a U form and a Propagate form or a reason

  Scenario: A removed form is named
    Given a temporary copy of go/ with one U form removed
    When tools/go_uncertain_coverage.py runs on the copy
    Then it fails and names the missing function

  Scenario: Weak reasons fail
    Given the reasoned list with an empty reason or the reason "not written yet"
    When the reasons are checked
    Then the coverage test fails

  Scenario: Gate and changelog
    Given tools/gate.sh and CHANGELOG.md
    When they are read
    Then the gate runs the coverage test and the changelog has a line for the Go uncertainty forms
