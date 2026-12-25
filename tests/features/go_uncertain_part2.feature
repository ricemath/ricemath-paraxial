Feature: Go uncertain forms, part 2
  Scenario: Part 2 functions have U and Propagate forms in go/
    Given the C header functions that go/ still lacks after part 1
    When part 2 is added
    Then each of the written functions has an exported U form and an exported Propagate form in go/ with the tests in go/uncertain_part2_test.go, and the others are named with a reason
