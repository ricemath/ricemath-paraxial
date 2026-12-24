Feature: Python functions accept measured scalar inputs

  Scenario: Plain Python compatibility
    Given the Python functions without measured inputs
    When every scoped function runs with plain numbers
    Then the result is the plain result and no measured lookup happens

  Scenario: Python measured inputs
    Given a measured focal length
    When thin_lens runs with it
    Then the nominal matches the plain call and the deviation follows the derivative

  Scenario: Python preserves correlations
    Given one measured input shared by two calls
    When the caller subtracts the two results
    Then the deviation is zero and the correlation matrix reaches C

  Scenario: Python correlated inputs reach C
    Given one measured input shared by two calls
    When an input is correlated with another through covariance support
    Then C receives the stated correlation matrix

  Scenario: Python propagation errors
    Given bad deviations and out-of-range nominals
    When Python evaluates the inputs
    Then the error names std_dev or the affected input

  Scenario: Python limits and corners
    Given a measured input within two deviations of its limit
    When Python propagates the uncertainty
    Then a NearLimitWarning names the input

  Scenario: Python jump availability
    Given a measured geometry at the confocal seam
    When Python evaluates the result
    Then losing every output raises a binding error and a lost field is None with a reason

  Scenario: Python rejects uncertain batch elements
    Given a batch array containing an uncertain number
    When the Python batch function runs
    Then it raises a clear type error

  Scenario: Python overload order
    Given the Python type stub
    When its overloads are inspected
    Then the plain signature comes first and the next overload accepts uncertain inputs
