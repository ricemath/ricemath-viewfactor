# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.4.1 | BSD-3-Clause | documentation | the oracle (routes O and S), imported by `tools/oracle/formulas.py` |
| numpy | 2.5.5 | BSD-3-Clause | documentation | the float64 and float32 mirror of the methods in the generator (tolerance factors) |
| scipy | 1.18.1 | BSD-3-Clause | documentation | route X values: the generator calls `scipy.integrate.quad` and `dblquad` (`tools/oracle/formulas.py`, `X_TABLE`); source not read |
| Howell, J. R., A Catalog of Radiation Heat Transfer Configuration Factors | online | terms of use not checked | no (until the owner checks the terms) | named by the plan as the catalogue; not opened (`read: none`) |
| Siegel, R. and Howell, J. R., Thermal Radiation Heat Transfer | as published | book (cite, no text copied) | text | not read for the seed (`read: none`), not on the machine of the seed session |
| Hottel, H. C. and Sarofim, A. F., Radiative Transfer | as published | book (cite, no text copied) | text | the crossed-strings method; not read for the seed (`read: none`) |
| The original papers that the catalogue entries cite | as published | papers (cite, no text copied) | text | the plan says "use the papers"; none read for the seed |

The Rust code is written new from the closed forms as the textbooks give them. No upstream code is
ported, and no code of another view-factor library was read. The closed forms were written from
memory of the textbook forms in the seed session and each was checked against an independent
numerical integral of its definition (route S, `PLAN.md`). The stable forms of the stub docs (for
example `ln_1p(X^2 Y^2 / (1 + X^2 + Y^2))` for the logarithm of the parallel rectangles) were
derived in the seed session and checked against the oracle.

The oracle environment of the owner holds the packages `ht`, `fluids`, `gsw`, `acoustics` and
`miepython` too. None of them has a view-factor function; none was called for this crate.

Do not read (owner rule, see `AGENTS.md`): Numerical Recipes (any edition, also its code), GSL and
any other GPL or LGPL code. Their existence may be named; their text and code may not be read or
copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL
library or of Numerical Recipes, and did not read the source of scipy or of any view-factor
library, while writing this repository. Nothing was downloaded.

Microsoft Excel C API reference (public documentation on Microsoft Learn): used for interoperability facts only (XLOPER12 type layout, xltype* and xlf*/xlc* constants, Excel12/Excel12v and xlAutoOpen/xlAutoClose/xlAutoFree12 signatures, calling convention). No documentation text, SDK header (xlcall.h) or sample code is copied; the Excel XLL SDK files are not used. Owner-approved 2026-12-04.

## Citations of the closed forms

The specs record these citations. The "Read" column tells if anyone read the source text. `none`
means that no source text was read. The locator is `missing` where no one read a locator.

| Source | Used for | Locator | Read |
|---|---|---|---|
| J. R. Howell, A Catalog of Radiation Heat Transfer Configuration Factors | the catalogue of closed forms named by the plan; terms of use not checked, not opened | missing | none |
| R. Siegel and J. R. Howell, Thermal Radiation Heat Transfer | the textbook closed forms | missing | none |
| H. C. Hottel and A. F. Sarofim, Radiative Transfer | the crossed-strings method | missing | none |
| mpmath 1.4.1 | routes O and S of the oracle | routes O and S in the oracle | none |
| scipy 1.18.1 | route X quadrature; its source was not read | route X in the oracle | none |
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-22 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |
