# Replay of the oracle fixtures (tests/fixtures/values.tsv) through the R functions.
# RICEMATH_VIEWFACTOR_FIXTURES names the fixture file. A missing variable or file is an error.

fixture_path <- function() {
  path <- Sys.getenv("RICEMATH_VIEWFACTOR_FIXTURES", unset = "")
  if (!nzchar(path)) stop("RICEMATH_VIEWFACTOR_FIXTURES is not set")
  if (!file.exists(path)) stop(paste("fixture file not found:", path))
  path
}

read_fixture <- function() {
  lines <- readLines(fixture_path())
  lines <- lines[!startsWith(lines, "#")]
  header <- strsplit(lines[1L], "\t", fixed = TRUE)[[1L]]
  rows <- strsplit(lines[-1L], "\t", fixed = TRUE)
  lapply(rows, function(r) stats::setNames(as.list(r), header[seq_along(r)]))
}

ns <- asNamespace("ricemathviewfactor")
eps <- 2^-52

test_that("scalar-argument rows of the fixture agree with the oracle", {
  rows <- read_fixture()
  expect_gt(length(rows), 1000L)
  checked <- 0L
  for (row in rows) {
    if (!exists(row[[1L]], envir = ns, inherits = FALSE)) next
    fn <- get(row[[1L]], envir = ns)
    args <- unlist(row[paste0("a", 1:9)], use.names = FALSE)
    args <- args[args != "-"]
    if (length(formals(fn)) != length(args)) next
    if (row$error != "-") next
    got <- do.call(fn, as.list(as.numeric(args)))
    want <- as.numeric(row$o)
    tol <- as.numeric(row$k) * eps * as.numeric(row$scale)
    expect_lte(abs(got - want), tol, label = paste(row[[1L]], paste(args, collapse = " ")))
    checked <- checked + 1L
  }
  expect_gt(checked, 500L)
})

test_that("an input that is not allowed gives an R error with the kind and the name", {
  expect_error(concentric_spheres(-1, 2), "invalid_input: r_inner")
})

test_that("an error row of the fixture gives an R error", {
  rows <- Filter(function(r) startsWith(r$error, "InvalidInput:"), read_fixture())
  expect_gt(length(rows), 0L)
  hits <- 0L
  for (row in rows) {
    if (!exists(row[[1L]], envir = ns, inherits = FALSE)) next
    fn <- get(row[[1L]], envir = ns)
    args <- unlist(row[paste0("a", 1:9)], use.names = FALSE)
    args <- args[args != "-"]
    if (length(formals(fn)) != length(args)) next
    expect_error(do.call(fn, as.list(as.numeric(args))), "invalid_input")
    hits <- hits + 1L
  }
  expect_gt(hits, 0L)
})

# Given the C library version, when queried from R, then it is one version string.
test_that("version returns the native library version", {
  text <- version()
  expect_type(text, "character")
  expect_length(text, 1L)
  expect_match(text, "^[0-9]+\\.[0-9]+\\.[0-9]+$")
})
