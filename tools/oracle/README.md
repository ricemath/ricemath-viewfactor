# tools/oracle

Python tools that make the fixtures. They need mpmath, numpy and scipy. The gate does not run them;
it checks their output with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `formulas.py` | The only Python text of the oracle: route O (each closed form in mpmath), route S (an independent calculation: the defining integral by `mpmath.quad`, the corner-function sum, or exact rational arithmetic) and route X (scipy quadrature in float64, `X_TABLE`). |
| `mirror.py` | A float64 and float32 mirror (numpy) of the methods of the crate and of the stub module docs, and of their input checks. It sets the tolerance factor `k` of each fixture row and the error name of each input error row. It is not code under test. |
| `gen_fixtures.py` | The grids, the input error rows, the scales and the tolerance factors. Writes `values.tsv`, `values_f32.tsv` and `MANIFEST`. It stops when routes O and S differ, when the mirror and the oracle do not agree on a value or a no-value case, or when a row cannot be computed. |

Run from the repository root (a few minutes; route S integrates), with a Python that has the three
packages:

```
nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

`--density K --out DIR` writes `values.tsv` and `values_f32.tsv` with about K times the grid and
route S rows (today's rows kept, new points between them) to `DIR`, with no `MANIFEST`; a new point that fails a check is dropped and reported. `--out` is
required when K > 1 and may not be in `tests/fixtures/`; the default K = 1 output is unchanged.

A change of `formulas.py`, `mirror.py` or `gen_fixtures.py` changes their sha256 in `MANIFEST`, so the
gate fails until the generator is run again. Function rows do not run it and do not edit this
directory.
