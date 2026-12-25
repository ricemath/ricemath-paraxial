Feature: The Ada user page shows the uncertainty forms

  Scenario: User page names each function
    Given docs/ada.md
    When the test compares it with the Ada functions that have an uncertainty form
    Then the page names each function

  Scenario: Page examples run
    Given the example of a plain call and the example with an uncertainty in docs/ada.md
    When the test compiles and runs them against the library
    Then the two examples exit 0

  Scenario: Generated pages are current
    Given the committed pages in docs/pages/
    When the page check runs again
    Then the pages are current and the check exits 0
