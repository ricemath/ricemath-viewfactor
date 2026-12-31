# Assistant function descriptions

`functions.json` describes the 51 plain functions exported by `pyrmathviewfactor`.
The package exposes its single-precision forms as `_f32`; it accepts measured
numbers through the ordinary calls rather than exporting separate `_u` functions.
The `forms` lists name only forms exported by this Python package.

Lengths use any one common unit in a call. `length` means that chosen unit;
`area` means its square, or any common area unit for the area-only relations.
`1` means dimensionless, including integer counts, and `rad` means radians.
The enclosure solver uses compatible power and area units: its heat flow is
the area unit times the unit of the supplied blackbody emissive power per area.
Its workspace mixes dimensionless matrix coefficients and emissive powers.

Examples contain Python keyword arguments. Rectangle records are objects with
`x0`, `x1`, `y0`, `y1`. The polygon API returns a tuple, represented as a JSON
array in the order described by `outputs`. The enclosure API returns `None` and
writes `q`; its stored example result is the resulting `q` array. The checker
copies argument lists before executing these examples.

`source` is `derivation` or `definition` for those bibliography classifications.
For the remaining textbook classifications it names the existing bibliography
work key. Such a key does not claim that a source was read: the finite coaxial
cylinder formulas and triangle formula retain the bibliography's `read: none`
and missing locator. See `docs/bibliography/functions.toml` and the corresponding
method pages for the complete provenance. No new external source was used.

`questions.tsv` contains 50 natural-language search questions spanning every
group. The search, example comparison, and fault-injection self-test use the
checker supplied with this task. The repository adaptations support compiled
pyo3 functions, rectangle construction, and caller-owned enclosure outputs.

After an intentional example change, run:

```sh
PYTHONPATH=python python3 tools/check_assistant.py pyrmathviewfactor --write
PYTHONPATH=python python3 tools/check_assistant.py pyrmathviewfactor --self-test
PYTHONPATH=python python3 tools/check_assistant.py pyrmathviewfactor
PYTHONPATH=python python3 tests/assistant/test_assistant.py
```

The C shared library must be built, or `RICEMATH_VIEWFACTOR_LIB` must name it.
The last command also opens `assistant.json` with `importlib.resources.files`.
The gate repeats it with the installed wheel and isolated Python imports.
