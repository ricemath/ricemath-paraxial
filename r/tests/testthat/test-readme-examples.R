# Runs every ```r block of r/README.md, in order, in one new environment.
# The install commands are in a sh block and are not run. Each block stops the test when it fails.
# When the page is missing, the test fails.

test_that("every R example of the page runs in order", {
  path <- Sys.getenv("R_README", "../../README.md")
  expect_true(file.exists(path))
  lines <- readLines(path)
  starts <- which(lines == "```r")
  expect_gt(length(starts), 0)
  env <- new.env(parent = environment())
  for (s in starts) {
    close <- which(lines[(s + 1):length(lines)] == "```")[1] + s
    code <- lines[(s + 1):(close - 1)]
    for (e in parse(text = code)) eval(e, env)
  }
  expect_true(TRUE)
})
