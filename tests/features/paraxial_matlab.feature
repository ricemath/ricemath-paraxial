Feature: MATLAB functions accept measured scalar structs

  Scenario: Plain MATLAB compatibility
    Given the MATLAB gateway built against the C library
    When the Octave measured tests run
    Then every Octave measured test passes

  Scenario: MATLAB reference results
    Given the MATLAB gateway built against the C library
    When the Octave measured tests run
    Then every Octave measured test passes

  Scenario: MATLAB input errors
    Given the MATLAB gateway built against the C library
    When the Octave measured tests run
    Then every Octave measured test passes

  Scenario: MATLAB range warnings
    Given the MATLAB gateway built against the C library
    When the Octave measured tests run
    Then every Octave measured test passes

  Scenario: MATLAB corners
    Given the MATLAB gateway built against the C library
    When the Octave measured tests run
    Then every Octave measured test passes

  Scenario: MATLAB jumps
    Given the MATLAB gateway built against the C library
    When the Octave measured tests run
    Then every Octave measured test passes

  Scenario: MATLAB usage examples
    Given the MATLAB page docs/matlab.md
    When its section order is read
    Then plain usage comes before the measured section and the measured section has the required statements

  Scenario: Final binding verification
    Given the MATLAB gateway built against the C library
    When the MATLAB generator checks its files
    Then the generated files are current
