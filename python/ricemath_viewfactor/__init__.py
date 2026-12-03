# Copyright (c) 2026 Kevin J. Rice
"""Radiation view factors through the native C library, with caller-owned errors."""

from . import _errors, _functions, _native

__version__ = _native.LIB.rm_viewfactor_version().decode()
_exports = [
    "ErrorKind",
    "InvalidInputError",
    "LibraryNotFoundError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "Rect",
    "UnknownError",
    "ViewfactorError",
]
for _name in _exports:
    globals()[_name] = getattr(_errors, _name, getattr(_functions, _name, None))
LibraryNotFoundError = _native.LibraryNotFoundError
for _name, _parameters in _functions.FUNCTIONS.items():
    for _single in (False, True):
        _function = _functions.make(_name, _parameters, single=_single)
        globals()[_function.__name__] = _function
        _exports.append(_function.__name__)

__all__ = list(_exports)
