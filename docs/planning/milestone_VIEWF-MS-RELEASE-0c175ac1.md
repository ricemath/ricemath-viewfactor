# Milestone VIEWF-MS-RELEASE-0c175ac1: Release: the next version

- VIEWF-MUTANTS-5-ELEMENT-VIEWS-RELATIONS-DISK-PAIRS | Viewfactor tests: kill the 17 mutants that the tests do not catch in src/element_views.rs, src/relations.rs, src/disk_pairs.rs, src/offset_rectangles.rs and src/sphere_views.rs. | 3a518932e1b242719db97e314229c3ace7548ec6
- VIEWF-PYTHON-PYO3-PYRMATHVIEWFACTOR | Python pyrmathviewfactor by pyo3: a compiled module with the same names as the ctypes package, inside the same wheel | none (closed without a recorded merge)
  - VIEWF-PYTHON-PYO3-PYRMATHVIEWFACTOR-1 | pyo3 package python/pyo3 with module pyrmathviewfactor._native_pyo3 and exception classes equal to _errors.py | ca48c6a088f7efe51699cc1dea06b116cb4fa1ea
  - VIEWF-PYTHON-PYO3-PYRMATHVIEWFACTOR-2 | pyo3 module: every public ctypes function with the same names, parameters, defaults, f64 and f32 forms | 6a06c7ac33dc62f628eb85180797deb8331f012e
  - VIEWF-PYTHON-PYO3-PYRMATHVIEWFACTOR-3 | pyo3 replay with equal bits, __init__ switch, maturin wheel, wheels workflow, gate wheel step and docs/python.md | b41aba6bdbaa2ef83866dd915261289afebd84ab
  - VIEWF-PYTHON-WHEEL-PYRMATHVIEWFACTOR | Python wheel pyrmathviewfactor: the Rust C library inside a platform wheel, import package pyrmathviewfactor, gate step, wheel workflow | bcd6cdd4a801410897e626aa9ed533862928c157
