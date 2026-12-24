library(ricemath.paraxial)
# Each test_that title is a scenario of tests/features/paraxial_r.feature.

reference <- function() {
  rows <- strsplit(readLines(Sys.getenv("UNCERTAIN_REFERENCE", "../../../tests/data/uncertain_reference.tsv")), "\t")
  lapply(rows, function(r) list(name = r[1], field = r[2],
    inputs = as.double(strsplit(r[3], ";")[[1]]), grad = as.double(strsplit(r[4], ";")[[1]])))
}

test_that("Plain R compatibility", {
  expect_identical(thin_lens(0.1), c(a = 1, b = 0, c = -10, d = 1))
  expect_identical(names(formals(thin_lens)), "focal_length")
  expect_error(thin_lens("x"), "expected 1 number(s)", fixed = TRUE)
  expect_error(thin_lens(0), class = "paraxial_error")
  expect_error(thin_lens(list(1)), "expected 1 number(s)", fixed = TRUE)
  expect_false(grepl("Imports", paste(readLines(system.file("DESCRIPTION", package = "ricemath.paraxial")), collapse = "\n")))
})

test_that("R measured inputs", {
  f <- meas(0.1, 1e-3)
  r <- thin_lens(f)
  expect_identical(vapply(r, nominal, 0, USE.NAMES = FALSE), unname(thin_lens(0.1)))
  expect_equal(std_dev(r$c), 1e-3 / 0.1^2, tolerance = 1e-9)
  expect_equal(std_dev(r$a), 0)
  mixed <- thin_lens_image(meas(0.1, 1e-3), 0.3)
  expect_identical(nominal(mixed$distance), unname(thin_lens_image(0.1, 0.3)["distance"]))
  exact <- thin_lens(meas(0.1, 0))
  expect_equal(std_dev(exact$c), 0)
  # every row of the reference table, each input an independent source of known deviation
  for (row in reference()) {
    shape <- shapes[[row$name]]
    if (any(shape < 0L) || sum(shape) != length(row$inputs)) next
    s <- 1e-7 * pmax(abs(row$inputs), 1e-3)
    m <- lapply(seq_along(row$inputs), function(i) meas(row$inputs[i], s[i]))
    at <- cumsum(c(0L, shape))
    args <- lapply(seq_along(shape), function(k) {
      part <- m[(at[k] + 1L):at[k + 1L]]
      if (shape[k] == 1L) part[[1L]] else part
    })
    out <- suppressWarnings(do.call(row$name, args))
    cell <- if (inherits(out, "rm_test")) out else out[[row$field]]
    # the table names a pair by its position (spot_1) where the plain result names it (mirror_1)
    if (is.null(cell)) cell <- out[[as.integer(sub(".*_", "", row$field))]]
    expect_true(is_m <- !is.null(cell) && inherits(cell, "rm_test"), info = paste(row$name, row$field))
    if (!is_m) next
    expect_equal(std_dev(cell), sqrt(sum((row$grad * s)^2)), tolerance = 1e-6, info = row$name)
  }
})

test_that("R preserves correlations", {
  f <- meas(0.1, 1e-3)
  d <- thin_lens(f)$c - thin_lens(f)$c
  expect_equal(std_dev(d), 0)
  w <- meas(1e-3, 1e-8, c(k = 1e-8))
  l <- meas(6.33e-7, 1e-10, c(k = 1e-10))
  z <- rayleigh_range(w, l, 1)
  gw <- 2 * pi * 1e-3 / 6.33e-7
  gl <- -pi * 1e-6 / 6.33e-7^2
  expect_equal(std_dev(z), abs(gw * 1e-8 + gl * 1e-10), tolerance = 1e-6)
  free <- rayleigh_range(meas(1e-3, 1e-8), meas(6.33e-7, 1e-10), 1)
  expect_equal(std_dev(free), sqrt((gw * 1e-8)^2 + (gl * 1e-10)^2), tolerance = 1e-6)
})

test_that("R propagation errors", {
  for (bad in list(-1, Inf, NaN)) {
    e <- tryCatch(thin_lens(meas(0.1, bad)), error = function(e) e)
    expect_s3_class(e, "paraxial_error")
    expect_match(e$message, "std_dev")
  }
  expect_error(thin_lens(meas(0, 0.1)), class = "paraxial_error")
  expect_error(beam_radius(meas(-1, 0.1), 1, 1), class = "paraxial_error")
})

test_that("R limits and corners", {
  call <- function() rayleigh_range(meas(1e-3, 0.6e-3), 6e-7, 1)
  w <- tryCatch(call(), warning = function(w) w)
  expect_s3_class(w, "near_limit")
  expect_match(w$message, "waist_radius")
  r <- suppressWarnings(call())
  expect_equal(nominal(r), pi * 1e-6 / 6e-7)
  expect_silent(rayleigh_range(meas(1e-3, 1e-5), 6e-7, 1))
})

test_that("R jump availability", {
  assemble <- ricemath.paraxial:::assemble
  parts <- list(meas(1, 0.1), 2)
  known <- c(TRUE, FALSE)
  res <- list(value = c(1, 2), note = c(0L, 2L * 1L + 256L), grad = c(1, 0, 0, 1))
  out <- assemble(res, parts, known, "system_image", c("a", "b"), list(c("distance", "magnification")))
  expect_true(is.na(out$magnification))
  expect_s3_class(out$distance, "rm_test")
  expect_match(attr(out, "unavailable")[["magnification"]], "(a)", fixed = TRUE)
  none <- list(value = c(1, 2), note = c(258L, 258L), grad = c(1, 0, 0, 1))
  expect_error(assemble(none, parts, known, "system_image", c("a", "b"), list(c("d", "m"))), class = "paraxial_error")
  single <- list(value = 1, note = 258L, grad = 1)
  expect_error(assemble(single, parts[1], TRUE, "rayleigh_range", "a", list("")), class = "paraxial_error")
})

test_that("R rejects uncertain batch elements", {
  e <- tryCatch(system_matrix(list(meas(1, 0.1), 0, 0, 1)), error = function(e) e)
  expect_s3_class(e, "paraxial_type_error")
  expect_match(e$message, "uncertain number is not accepted")
  expect_identical(system_matrix(c(1, 0, 0, 1)), system_matrix(c(1, 0, 0, 1)))
})
