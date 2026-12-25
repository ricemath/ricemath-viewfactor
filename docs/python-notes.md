# pyrmathviewfactor: notes for Python users

## Number types

Every number argument is a real number: `float`, `int`, `fractions.Fraction` or `decimal.Decimal`.
The functions without a suffix calculate in 64-bit `float`.
The functions with the suffix `_f32`, for example `coaxial_disks_f32`, calculate in 32-bit `float`.
Every scalar result is a Python `float`.
An `_f32` result is the 32-bit value, widened exactly to a Python `float`.

```python
import pyrmathviewfactor as vf

print(vf.parallel_rectangles(1, 1, 1))
print(vf.parallel_rectangles_f32(1, 1, 1))
```

The first line prints `0.19982489569838735`.
The second line prints `0.19982488453388214`.
A `str` or `None` raises `TypeError` in the wheel.
An `int` that is too large for a `float` raises `OverflowError`.

## Sequences and buffers

Some functions take a sequence of numbers or write into a sequence.
`summation_remainder` takes the known view factors as a list, a tuple or an `array`.
`sphere_to_triangle` takes three points, each with three coordinates.
A point with another length raises `ValueError`.
`gray_enclosure_heat_flows` returns `None`.
It writes its results into the lists `work` and `q`.
`work` needs `n * (n + 1)` entries.

```python
import pyrmathviewfactor as vf

known = [vf.parallel_rectangles(1, 1, 1)] + [vf.perpendicular_rectangles(1, 1, 1)] * 4
print(f"{vf.summation_remainder(known):.3g}")
```

The code prints `1.11e-16`.
The package has no function that returns a list.

## NaN and infinity

An input that is not finite raises `InvalidInputError`.
This is true for `nan` and for `inf`.
In an `_f32` function, a value that is too large for 32 bits becomes infinity, so it raises the same error.

```python
import math

import pyrmathviewfactor as vf

try:
    vf.parallel_rectangles(math.nan, 1.0, 1.0)
except vf.InvalidInputError as error:
    print(error.name, error.reason)
```

The code prints `a must be finite`.

## Exceptions

A failed calculation raises a subclass of `ViewfactorError`.
Each class matches a C status kind of the C library.

| Class | C kind and status | Also a |
| --- | --- | --- |
| `InvalidInputError` | `invalid_input` (1) | `ValueError` |
| `NoValueError` | `no_value` (2) | `ArithmeticError` |
| `NullPointerError` | `null_pointer` (3) | `ValueError` |
| `PanicError` | `panic` (4) | `ArithmeticError` |
| `UnknownError` | `unknown_error` (5) or an unknown kind | none |

The pyo3 module raises the same classes as the ctypes layer.
The Rust error `InvalidInput` becomes `InvalidInputError`.
The Rust error `NoValue` becomes `NoValueError`.
An exception has the fields `status`, `kind`, `kind_name`, `position`, `name` and `reason`.
`position` is the zero-based position of the bad argument, or `None`.
The fields `expected`, `found`, `index`, `expected_value` and `found_value` are `None` when the error does not set them.
`LibraryNotFoundError` is an `OSError`.
It means that the ctypes layer found no C library.

```python
import pyrmathviewfactor as vf

try:
    vf.concentric_spheres(2.0, 1.0)
except vf.ViewfactorError as error:
    print(error.kind_name, error.name, error.position, error.status)
```

The code prints `invalid_input r_outer 1 513`.

## Keyword arguments

You can give each argument by position or by keyword.
The keyword names are the names in the stubs, for example `r1`, `r2` and `h`.
Functions have no default values: you must give every argument.
A missing or extra argument raises `TypeError`.

```python
import pyrmathviewfactor as vf

print(vf.coaxial_disks(r1=1.0, r2=1.0, h=1.0))
```

## Rectangles

The functions `parallel_rectangles_offset` and `perpendicular_rectangles_offset` take two `Rect` values.
`Rect` is an immutable record with the fields `x0`, `x1`, `y0` and `y1`.

```python
import pyrmathviewfactor as vf

first = vf.Rect(0, 2, 0, 3)
second = vf.Rect(1, 4, 2, 6)
print(f"{vf.parallel_rectangles_offset(first, second, 0.5):.6f}")
```

The code prints `0.167211`.

## Threads and the GIL

You can call the functions from any Python thread.
The pyo3 module releases the GIL while the Rust core calculates.
`ctypes` releases the GIL during each call of the C library.
The C library has no state.
The test `python/tests/test_threads.py` runs every fixture call from eight threads.

## pyo3 module or ctypes layer

The package uses the compiled module `pyrmathviewfactor._native_pyo3` when it imports.
If it does not import, the package uses the ctypes layer over the C library.
`pyrmathviewfactor.BACKEND` is `"pyo3"` or `"ctypes"`.
Both paths give the same result bits and the same exception classes.
A wheel holds both parts, so `BACKEND` is `"pyo3"` after a normal install.

```python
import pyrmathviewfactor as vf

print(vf.BACKEND in ("pyo3", "ctypes"))
```

The code prints `True`.
`pyrmathviewfactor.__version__` is the version of the module or of the C library that the package loaded.

## Source package and free-threaded Python

The source package holds the Rust sources, and the pyo3 module file also holds the C functions, so `pip` builds it on any system with Rust and needs no built C library. Free-threaded Python 3.14t cannot use the abi3 wheels, so the workflow builds its own wheels with `--no-default-features --features free-threaded`. Both builds put `extra-` in the artifact name, so the publish job does not take them.

## Differences from the Rust API

- The Rust functions are generic over `f64` and `f32`. Python has one function for each type: a plain name and an `_f32` name.
- A Rust `Result` becomes a return value or an exception.
- A Rust slice becomes a Python sequence.
- A rectangle is a `Rect` value.
- The units are the same: use one length unit in a call, and angles in radians.
- The package gives the same result bits as the Rust core.

See [the Python reference](python.md) for the full API.
