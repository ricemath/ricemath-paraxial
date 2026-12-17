library(ricemath.paraxial)

# A value of the right shape that the C library rejects, or that the wrapper rejects.
bad_call <- function(name) {
  args <- lapply(shapes[[name]], function(n) rep(NaN, if (n < 0L) 4L else n))
  tryCatch(do.call(name, args), error = function(e) e)
}

test_that("each function gives an error for input that is not valid", {
  for (name in names(shapes)) {
    expect_s3_class(bad_call(name), "error")
  }
})

test_that("a rejected input gives a typed error and R goes on", {
  error <- expect_error(thin_lens(0), class = "paraxial_error")
  expect_identical(error$field, "focal_length")
  expect_gt(error$status, 0L)
  expect_identical(thin_lens_image(0.1, 0.2), c(distance = 0.2, magnification = -1))
})

test_that("a wrong length, type or whole number is an error", {
  expect_error(compose(c(1, 0), c(1, 0, 0, 1)), "expected 4")
  expect_error(thin_lens("a"), "expected 1")
  expect_error(matrix_power(c(1, 0, 0, 1), -1), "whole number")
  expect_error(matrix_power(c(1, 0, 0, 1), 1.5), "whole number")
  expect_error(system_matrix(list(c(1, 2, 3))), "groups of 4")
})

test_that("the library version is text", {
  expect_match(library_version(), "^[0-9]+\\.[0-9]+")
})
