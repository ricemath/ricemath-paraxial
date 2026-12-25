Feature: Ada uncertain forms of the first half of the C functions

  Scenario: New forms agree with the reference
    Given the reference data that the Ada tests use
    When the Ada tests run each new form of the first half
    Then the value, the standard deviation and the gradient agree with the reference

  Scenario: Correlated, seam and near-limit cases
    Given a correlated case, a seam case and a near-limit case for first-half functions
    When the Ada tests run them
    Then the variance includes the correlation and the notes are the same as those of the Rust core

  Scenario: Value bits equal the plain call
    Given the same input values
    When the plain call and the new uncertain form of each first-half function run
    Then the two values have the same bits
