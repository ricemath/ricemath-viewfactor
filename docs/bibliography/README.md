# Register of sources and methods

This folder says, for each public function of the modules in `modules.txt`, where its method comes
from and how it works. A gap stays visible until it is closed.

## Files

- `works.toml`: one table for each work, `[brent1973]` (first author and year). Keys: `kind`
  (paper, book, standard, report, dataset, web, code), `authors` (list), `title`, `year`, and when
  they exist `container`, `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`.
  `checked` says where the data were checked and the date, or "no".
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`;
  `["Type::*"]` covers the plain accessors of a type. Keys: `kind`, `method`
  (`docs/methods/<module>.md#<heading>`), `refs` (a list of `{work, locator, read, via, role}`),
  `note`. `read` is `direct`, `via` (then `via` is the key of the work that was read) or `none`.
  `role` is formula, algorithm, constants, range or see-also.
- `kind` is published, textbook, derived (this repository derives it), definition, algorithm,
  constants or same-as (a bulk, `_u`, `_into` or typed form; `of` is the plain function; no refs).
- `../methods/<module>.md`: a section for each function that is not same-as. It is written by
  `tools/bibliography_methods.py --write` from the doc comment of the function.
- `../missing-citations.txt`: `name<TAB>reason`, one line for each function that is not complete.
  `first-gaps.txt` holds the names at the start; it only gets shorter.
- `works.bib`, `../pages/bibliography.md`, the `# References` part of each rustdoc, the Sources
  line in `../pages/functions.md` and one README line are written by
  `python3 -I tools/bibliography.py --write`. Do not edit them by hand.

## Complete

A function is complete when it is definition or derived with its section (the definition or a
full derivation from stated starting equations); or another kind with one ref that has a locator
and `read` direct or via; or same-as a complete function. Fitted coefficients cannot be derived.
A work that nobody read has `read: none` and `locator: "missing"`; its function stays in the gap
list.

## Check

`python3 -I tools/bibliography.py --check` (in `tools/gate.sh`) fails, with the name and what to
write, when: a public function has no entry and is not in the gap list; a complete function is in
the gap list; an incomplete one is not; a gap name is not in `first-gaps.txt`; a name does not
exist in `src/`; a ref names no work; `via` or a heading is missing; a direct or via ref has no
locator; a spec citation with `work:` names no work or says more than the register; a written file
differs from what `--write` gives. The tests are in `tests/bibliography/`.
