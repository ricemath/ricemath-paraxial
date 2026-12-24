# Offline S3 test doubles for an uncertain number: nominal, std deviation and independent sources.
pkg <- asNamespace("ricemath.paraxial")
double_count <- 0L

meas <- function(nominal, sd, terms = NULL) {
  if (is.null(terms)) {
    double_count <<- double_count + 1L
    terms <- stats::setNames(sd, paste0("s", double_count))
  }
  structure(list(nominal = nominal, sd = sd, terms = terms), class = "rm_test")
}

derived <- function(nominal, terms) meas(nominal, sqrt(sum(terms^2)), terms)

Ops.rm_test <- function(e1, e2) {
  scale <- function(x) if (inherits(x, "rm_test")) x$terms else NULL
  value <- function(x) if (inherits(x, "rm_test")) x$nominal else x
  if (.Generic == "*") {
    k <- if (inherits(e1, "rm_test")) e2 else e1
    o <- if (inherits(e1, "rm_test")) e1 else e2
    return(derived(k * o$nominal, k * o$terms))
  }
  sign <- if (.Generic == "-") -1 else 1
  a <- scale(e1)
  b <- scale(e2)
  keys <- union(names(a), names(b))
  terms <- vapply(keys, function(k) {
    (if (k %in% names(a)) a[[k]] else 0) + sign * (if (k %in% names(b)) b[[k]] else 0)
  }, 0)
  derived(if (.Generic == "-") value(e1) - value(e2) else value(e1) + value(e2), terms)
}

registerS3method("Ops", "rm_test", Ops.rm_test)
registerS3method("nominal", "rm_test", function(x, ...) x$nominal, envir = pkg)
registerS3method("std_dev", "rm_test", function(x, ...) x$sd, envir = pkg)
registerS3method("covariance", "rm_test", function(x, y, ...) {
  keys <- intersect(names(x$terms), names(y$terms))
  sum(x$terms[keys] * y$terms[keys])
}, envir = pkg)
