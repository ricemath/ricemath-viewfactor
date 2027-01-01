# Copyright (c) 2026 Kevin J. Rice
"""Radiation view factors: the compiled pyo3 module when present, else ctypes over the C library."""

from . import _common, _number_forms
from ._number_dispatch import _install as _install_number_forms

try:
    from . import _native_pyo3 as _pyo3  # pyright: ignore[reportMissingModuleSource] -- compiled module; only its stub is in the tree
except ImportError:
    _pyo3 = None

_ERROR_NAMES = ["ViewfactorError", "InvalidInputError", "NoValueError", "NullPointerError"]
_ERROR_NAMES += ["PanicError", "UnknownError"]
_exports: dict[str, object] = {}
if _pyo3 is not None:
    # The wheel: the compiled module gives the functions and the exception classes.
    BACKEND = "pyo3"
    __version__ = _pyo3.__version__
    _exports.update((n, getattr(_pyo3, n)) for n in _ERROR_NAMES)
    _exports.update(ErrorKind=_common.ErrorKind, NearLimitWarning=_common.NearLimitWarning)
    _exports.update(Rect=_common.Rect, LibraryNotFoundError=_common.LibraryNotFoundError)
    for _name in _common.FUNCTIONS:
        for _suffix in ("", "_f32"):
            _exports[_name + _suffix] = getattr(_pyo3, _name + _suffix)
else:
    # The fallback: ctypes over the shared C library.
    from . import _errors, _functions, _native

    BACKEND = "ctypes"
    __version__ = _native.LIB.rm_viewfactor_version().decode()
    _exports.update((n, getattr(_errors, n)) for n in _ERROR_NAMES)
    _exports.update(ErrorKind=_errors.ErrorKind, NearLimitWarning=_common.NearLimitWarning)
    _exports.update(Rect=_functions.Rect, LibraryNotFoundError=_native.LibraryNotFoundError)
    for _name, _parameters in _functions.FUNCTIONS.items():
        for _single in (False, True):
            _function = _functions.make(_name, _parameters, single=_single)
            _exports[_function.__name__] = _function
_install_number_forms(_exports, _number_forms.FORMS)
globals().update(_exports)
__all__ = list(_exports)  # pyright: ignore[reportUnsupportedDunderAll] -- names are built at import time
