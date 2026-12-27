# The examples of the R page (r/README.md) run in order in one new environment.
# Left out: installation blocks (sh) and blocks that only show how a function is called. A block
# is an example when it assigns a value, loads the package or prints with cat(). A text block
# right after an example is the output the example must give (compared line by line).
# A missing page is a failure, and so is a page with no example.

readme_path <- function() {
  candidates <- c(file.path("r", "README.md"), "README.md", file.path("..", "..", "README.md"))
  found <- candidates[file.exists(candidates)]
  if (length(found) == 0L) stop("the R page README.md is not found")
  found[[1L]]
}

# The fenced blocks of the page: list of language, code lines and line number of the fence.
read_blocks <- function(path) {
  lines <- readLines(path, warn = FALSE)
  blocks <- list()
  i <- 1L
  while (i <= length(lines)) {
    if (startsWith(lines[[i]], "```")) {
      lang <- trimws(sub("^```", "", lines[[i]]))
      start <- i
      body <- character()
      i <- i + 1L
      while (i <= length(lines) && !startsWith(lines[[i]], "```")) {
        body <- c(body, lines[[i]])
        i <- i + 1L
      }
      blocks[[length(blocks) + 1L]] <- list(lang = lang, code = body, line = start)
    }
    i <- i + 1L
  }
  blocks
}

is_example <- function(block) {
  block$lang == "r" && any(grepl("<-|library\\(|cat\\(", block$code))
}

test_that("the examples of the R page run in order and give the printed output", {
  blocks <- read_blocks(readme_path())
  env <- new.env(parent = globalenv())
  examples <- 0L
  failures <- character()

  for (i in seq_along(blocks)) {
    block <- blocks[[i]]
    if (!is_example(block)) next
    examples <- examples + 1L
    expected <- NULL
    if (i < length(blocks) && blocks[[i + 1L]]$lang == "text") {
      expected <- trimws(blocks[[i + 1L]]$code, which = "right")
    }
    out <- tryCatch(
      capture.output(eval(parse(text = block$code), envir = env)),
      error = function(e) paste("error:", conditionMessage(e))
    )
    if (length(out) == 1L && startsWith(out, "error:")) {
      failures <- c(failures, sprintf("example at README.md line %d stops: %s", block$line, out))
      next
    }
    if (!is.null(expected) && length(expected) > 0L) {
      printed <- trimws(out, which = "right")
      if (!identical(printed, expected)) {
        failures <- c(failures, sprintf(
          "example at README.md line %d prints [%s], the page says [%s]",
          block$line, paste(printed, collapse = " | "), paste(expected, collapse = " | ")))
      }
    }
  }

  expect_gte(examples, 2L)
  expect_identical(failures, character())
})
