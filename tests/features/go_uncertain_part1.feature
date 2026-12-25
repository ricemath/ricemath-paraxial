Feature: Go uncertain forms, part 1
  Scenario: Part 1 functions have U and Propagate forms in go/
    Given the missing functions sorted by name
    When the first ceil(n/2) names are listed
    Then each has an exported U form and an exported Propagate form in go/
