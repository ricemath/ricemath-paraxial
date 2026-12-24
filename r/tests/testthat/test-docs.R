library(ricemath.paraxial)
# Runs the uncertainty example of r/README.md with the offline double of helper-uncertain.R.

test_that("R documentation example agrees", {
  lines <- readLines(Sys.getenv("R_README", "../../README.md"))
  start <- grep("^## Uncertainty", lines)[1]
  expect_false(is.na(start))
  rest <- lines[(start + 1):length(lines)]
  open <- grep("^```r$", rest)[1]
  close <- grep("^```$", rest)
  close <- close[close > open][1]
  code <- rest[(open + 1):(close - 1)]
  shown <- capture.output(for (e in parse(text = code)) {
    out <- withVisible(eval(e, environment()))
    if (out$visible) print(out$value)
  })
  out_open <- grep("^Output:$", rest)[1]
  fence <- grep("^```", rest)
  fence <- fence[fence > out_open]
  expected <- rest[(fence[1] + 1):(fence[2] - 1)]
  expect_identical(trimws(shown), trimws(expected))
})
