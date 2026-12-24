Feature: Same-name uncertainty calls are documented and the release gate is complete

  Scenario: Plain first documentation
    Given the user pages of the present bindings
    When their examples and section order are checked
    Then the plain call comes first and a later uncertainty section shows both calls

  Scenario: Documentation examples agree
    Given the documented examples and offline test doubles
    When the examples run for each present binding
    Then both calls use the same function name and the nominal bits agree

  Scenario: Complete binding coverage
    Given the scope page and the present language directories
    When the binding acceptance tests run
    Then every in-scope function is bound and the reference cases agree with the plain calls

  Scenario: Generated pages and scope
    Given the combined change
    When the repository checks and the page check run
    Then they succeed and the change stays within the size limits

  Scenario: Complete offline gate
    Given the completed head
    When the invoking process reports the gate result
    Then the exit status is 0 and the final line is GATE GREEN
