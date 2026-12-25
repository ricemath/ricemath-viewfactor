# Tests of numbers with an uncertainty in the R functions (features r_*.feature).
# Run by tests/r_uncertain.rs: Rscript uncertain_test.R <root> <shared object>.
# The test class "uncertain" below has the accessors and the operators; no package is loaded.

args <- commandArgs(trailingOnly = TRUE)
root <- args[1]
dll <- dyn.load(args[2])
for (r in getDLLRegisteredRoutines(dll)[[".Call"]]) {
  assign(paste0("C_", r$name), r, envir = globalenv())
}
source(file.path(root, "r/R/uncertain.R"))
source(file.path(root, "r/R/viewfactor.R"))

# --- the test class: a first-order form, nominal + sum(coef[id] * source[id]) ---
.counter <- 0
source_value <- function(nominal, sd) {
  .counter <<- .counter + 1
  coef <- sd
  names(coef) <- paste0("s", .counter)
  structure(list(nominal = nominal, coef = coef), class = "uncertain")
}
nominal <- function(x) UseMethod("nominal")
std_dev <- function(x) UseMethod("std_dev")
nominal.uncertain <- function(x) x$nominal
std_dev.uncertain <- function(x) sqrt(sum(x$coef^2))
combine <- function(a, b, sign) {
  ids <- union(names(a$coef), names(b$coef))
  coef <- setNames(rep(0, length(ids)), ids)
  coef[names(a$coef)] <- a$coef
  coef[names(b$coef)] <- coef[names(b$coef)] + sign * b$coef
  structure(list(nominal = a$nominal + sign * b$nominal, coef = coef), class = "uncertain")
}
as_unc <- function(x) if (inherits(x, "uncertain")) x else structure(
  list(nominal = x, coef = c(none = 0)), class = "uncertain")
Ops.uncertain <- function(e1, e2) {
  if (.Generic == "*") {
    k <- if (inherits(e1, "uncertain")) e2 else e1
    u <- if (inherits(e1, "uncertain")) e1 else e2
    return(structure(list(nominal = u$nominal * k, coef = u$coef * k), class = "uncertain"))
  }
  combine(as_unc(e1), as_unc(e2), if (.Generic == "+") 1 else -1)
}

failures <- 0
check <- function(label, ok) {
  if (!isTRUE(ok)) {
    failures <<- failures + 1
    cat("FAIL:", label, "\n")
  }
}
fails_with <- function(expr, pattern) {
  msg <- tryCatch({ expr; "" }, error = function(e) conditionMessage(e))
  nzchar(msg) && grepl(pattern, msg)
}

# --- reference rows (r_uncertain.feature: reference rows) ---
lines <- readLines(file.path(root, "tests/data/uncertain_reference.tsv"))[-1]
tested <- 0
for (line in lines) {
  f <- strsplit(line, "\t")[[1]]
  name <- f[1]
  xs <- as.double(strsplit(f[2], ",")[[1]])
  us <- as.double(strsplit(f[3], ",")[[1]])
  sd <- as.double(f[5])
  if (!exists(name) || name %in% c("parallel_rectangles_offset", "perpendicular_rectangles_offset", "shielded_plates_exchange")) next
  fn <- get(name)
  m <- Map(source_value, xs, us)
  got <- withCallingHandlers(do.call(fn, m), warning = function(w) invokeRestart("muffleWarning"))
  plain <- do.call(fn, as.list(xs))
  check(paste(name, "value bits"), identical(got$nominal, plain))
  check(paste(name, "std_dev"), isTRUE(all.equal(std_dev(got), sd, tolerance = 1e-9)))
  tested <- tested + 1
}
check("reference rows were tested", tested > 40)

# --- x - x (r_uncertain.feature: x - x) ---
x <- source_value(1.0, 0.05)
a <- cylinder_end_to_end(x, 2.5)
b <- cylinder_end_to_end(x, 3.0)
check("x - x differs from independent", abs(std_dev(a - b) - sqrt(std_dev(a)^2 + std_dev(b)^2)) > 1e-6)
check("x - x is zero", std_dev(a - a) == 0)

# --- rectangles and the whole number: parallel_rectangles_offset, shielded_plates_exchange ---
r1 <- list(source_value(0, 0.001), 1, 0, 1)
check("rect offset", inherits(parallel_rectangles_offset(r1, c(0, 1, 0, 1), 1), "uncertain"))
sh <- shielded_plates_exchange(source_value(0.8, 0.01), 0.7, 0.5, 2)
check("shields", identical(sh$nominal, shielded_plates_exchange(0.8, 0.7, 0.5, 2)))

# --- near limit (r_near_limit.feature) ---
caught <- NULL
res <- withCallingHandlers(
  coaxial_disks(source_value(0.02, 0.015), 1.0, 1.0),
  warning = function(w) { caught <<- w; invokeRestart("muffleWarning") })
check("near_limit has a result", std_dev(res) > 0)
check("near_limit class", inherits(caught, "viewfactor_near_limit"))
check("near_limit names the input", identical(caught$input, "r1") && grepl("r1", conditionMessage(caught)))
check("nominal outside is an error", fails_with(coaxial_disks(source_value(-0.2, 0.01), 1.0, 1.0), "invalid_input"))
check("plain outside is an error", fails_with(coaxial_disks(-0.2, 1.0, 1.0), "invalid_input"))

# --- seam (r_seam.feature): an infinite slope at the edge of the range has no output ---
check("jump with one output is an error",
      fails_with(parallel_cylinders(source_value(1, 0.01), source_value(2, 0.01)), "^no_value: "))
unavail <- .vf_assemble(list(a = NA_real_, b = 2), list(a = "step"))
check("unavailable maps the reason", identical(unavailable(unavail)$a, "step") && is.na(unavail$a) && unavail$b == 2)
check("print shows the reason", any(grepl("step", capture.output(print(unavail)))))
check("no field left is an error", fails_with(.vf_assemble(list(a = NA_real_), list(a = "step")), "step"))

# --- errors (r_errors.feature) ---
std_dev.bad <- function(x) x$raw
bad <- function(sd) structure(list(nominal = 1, coef = c(bad = 1), raw = sd), class = c("bad", "uncertain"))
for (v in c(-0.1, Inf, NaN)) {
  check(paste("std_dev", v), fails_with(cylinder_end_to_end(bad(v), 2.5), "std_dev"))
}
check("array type error", fails_with(summation_remainder(list(source_value(0.1, 0.01), 0.2)), "array takes plain"))
check("point array type error", fails_with(
  sphere_to_triangle(list(source_value(0, 0), 0, 0), c(1, 0, 0), c(0, 1, 0)), "array takes plain"))

# --- plain path (r_plain_unchanged.feature) ---
check("plain value", is.double(cylinder_end_to_end(1, 2)))
check("plain error text", fails_with(cylinder_end_to_end("x", 2), "^h must be one number|^r must be one number"))
check("plain call has no class", !inherits(cylinder_end_to_end(1, 2), "uncertain"))

if (failures > 0) quit(status = 1)
cat("R UNCERTAIN OK\n")
