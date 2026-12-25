# Given rows of tests/data/modes.tsv, when called through R, then every part is within 256 eps scale.
library(ricemath.paraxial)

test_that("the five mode functions replay the oracle rows", {
  lines <- readLines(test_path("../../../tests/data/modes.tsv"))
  lines <- lines[nzchar(lines) & !startsWith(lines, "#")]
  expect_gte(length(lines), 300)
  seen <- character(0)
  for (line in lines) {
    cells <- strsplit(line, "\t", fixed = TRUE)[[1]]
    name <- cells[1]
    args <- as.list(as.numeric(strsplit(cells[2], ";", fixed = TRUE)[[1]]))
    bound <- 256 * .Machine$double.eps * as.numeric(cells[7])
    result <- do.call(name, args)
    if (endsWith(name, "_amplitude")) {
      expect_named(result, c("re", "im"))
      expect_lte(abs(result[["re"]] - as.numeric(cells[3])), bound)
      expect_lte(abs(result[["im"]] - as.numeric(cells[4])), bound)
    } else {
      expect_lte(abs(result - as.numeric(cells[3])), bound)
    }
    seen <- union(seen, name)
  }
  expect_setequal(seen, c("hermite_gauss_amplitude", "hermite_gauss_intensity",
                          "laguerre_gauss_amplitude", "laguerre_gauss_intensity",
                          "elliptical_gauss_amplitude"))
})

test_that("a negative waist is an error", {
  expect_error(hermite_gauss_amplitude(0, 0, 0, 0, 0, -1, 1e-6, 1))
})
