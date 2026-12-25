# Replays the repository fixtures. The expected values are the results of the Rust library,
# written by the fixture_results example to the file RICEMATH_PARAXIAL_RESULTS.
library(ricemath.paraxial)

unhex <- function(text) {
  if (text == "-") return(numeric(0))
  vapply(strsplit(text, ";", fixed = TRUE)[[1]], function(h) {
    bytes <- as.raw(strtoi(substring(h, seq(1, 15, 2), seq(2, 16, 2)), 16L))
    readBin(bytes, "double", endian = "big")
  }, numeric(1), USE.NAMES = FALSE)
}

arguments <- function(name, values) {
  sizes <- shapes[[name]]
  if (sub("_f32$", "", name) == "system_matrix") return(list(values))
  if (sub("_f32$", "", name) == "system_seidel") {
    counts <- values[2:4]
    sizes <- c(counts, 2, 2)
    values <- values[-(1:4)]
  }
  stopifnot(sum(sizes) == length(values))
  ends <- cumsum(sizes)
  lapply(seq_along(sizes), function(i) values[seq_len(sizes[i]) + ends[i] - sizes[i]])
}

test_that("every function of the header agrees with the fixtures", {
  path <- Sys.getenv("RICEMATH_PARAXIAL_RESULTS")
  skip_if(path == "", "RICEMATH_PARAXIAL_RESULTS is not set")
  source_text <- paste(readLines(test_path("../../../wasm/src/lib.rs")), collapse = "\n")
  table <- regmatches(source_text, regexpr("FUNCTION_NAMES[^=]*=[^;]*;", source_text))
  names_in_order <- gsub('c"|"', "", regmatches(table, gregexpr('c"[a-z0-9_]+"', table))[[1]])

  lines <- readLines(path)
  expect_match(lines[length(lines)], "^END [0-9]+$")
  rows <- strsplit(lines[-length(lines)], "\t", fixed = TRUE)
  expect_gt(length(rows), 0)
  seen <- character(0)
  faults <- character(0)
  for (row in rows) {
    name <- names_in_order[as.integer(row[3]) + 1L]
    # The five mode functions are not bound in R yet; a later task binds them.
    if (grepl("^(hermite_gauss_(amplitude|intensity)|laguerre_gauss_(amplitude|intensity)|elliptical_gauss_amplitude)$", name)) next
    if (row[2] == "f32") name <- paste0(name, "_f32")
    seen <- union(seen, name)
    args <- unhex(row[5])
    # The transport table cannot carry l = -2147483648 (the WASM reader gives 0). The next
    # test checks that case against the fixture file.
    if (startsWith(name, "gouy_phase_laguerre_gauss") && args[4] == -2147483648) next
    got <- tryCatch(do.call(name, arguments(name, args)), error = function(e) e)
    status <- as.integer(row[7])
    good <- if (status != 0L) {
      inherits(got, "paraxial_error") && bitwAnd(got$status, 255L) == bitwAnd(status, 255L) &&
        got$field == (if (row[8] == "-") "" else row[8])
    } else {
      !inherits(got, "error") && identical(unname(got), unhex(row[6]))
    }
    if (!good) faults <- c(faults, paste(name, row[4]))
  }
  expect_identical(head(faults, 10), character(0))
  # The mode functions replay in test-modes.R from tests/data/modes.tsv.
  modes <- grepl("^(hermite_gauss_(amplitude|intensity)|laguerre_gauss_(amplitude|intensity)|elliptical_gauss_amplitude)(_f32)?$", names(shapes))
  expect_identical(setdiff(names(shapes)[!modes], seen), character(0))
})

test_that("the lowest azimuthal index agrees with the fixture file", {
  lines <- readLines(test_path("../../../tests/data/m2_beam.tsv"))
  rows <- strsplit(grep("^gouy_phase_laguerre_gauss\t.*;-2147483648\t-\t", lines, value = TRUE), "\t")
  expect_gt(length(rows), 0)
  for (row in rows) {
    args <- as.list(as.numeric(strsplit(row[3], ";", fixed = TRUE)[[1]]))
    expect_equal(do.call(gouy_phase_laguerre_gauss, args), as.numeric(row[5]), tolerance = 1e-12)
  }
})
