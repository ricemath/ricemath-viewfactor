# Copyright (c) 2026 Kevin J. Rice
"""Radiation view factors through the native C library."""

from . import _errors, _functions, _native

__version__ = _native.LIB.rm_viewfactor_version().decode()
_exports = {
    n: getattr(_errors, n)
    for n in [
        "ErrorKind",
        "InvalidInputError",
        "NoValueError",
        "NullPointerError",
        "PanicError",
        "UnknownError",
        "ViewfactorError",
    ]
}
_exports.update(Rect=_functions.Rect, LibraryNotFoundError=_native.LibraryNotFoundError)
for _name, _parameters in _functions.FUNCTIONS.items():
    for _single in (False, True):
        _function = _functions.make(_name, _parameters, single=_single)
        _exports[_function.__name__] = _function
globals().update(_exports)
__all__ = list(_exports)
