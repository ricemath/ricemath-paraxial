Feature: R functions accept uncertain scalar inputs

  Scenario: Plain R compatibility
    Given the R package built against the C library
    When the R scenario "Plain R compatibility" runs
    Then the R scenario passes

  Scenario: R measured inputs
    Given the R package built against the C library
    When the R scenario "R measured inputs" runs
    Then the R scenario passes

  Scenario: R preserves correlations
    Given the R package built against the C library
    When the R scenario "R preserves correlations" runs
    Then the R scenario passes

  Scenario: R propagation errors
    Given the R package built against the C library
    When the R scenario "R propagation errors" runs
    Then the R scenario passes

  Scenario: R limits and corners
    Given the R package built against the C library
    When the R scenario "R limits and corners" runs
    Then the R scenario passes

  Scenario: R jump availability
    Given the R package built against the C library
    When the R scenario "R jump availability" runs
    Then the R scenario passes

  Scenario: R rejects uncertain batch elements
    Given the R package built against the C library
    When the R scenario "R rejects uncertain batch elements" runs
    Then the R scenario passes
