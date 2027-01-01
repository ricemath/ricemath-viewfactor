# Copyright (c) 2026 Kevin J. Rice
"""Select number forms without importing optional number packages."""

import math
import sys
from collections.abc import Callable, Iterable, Sequence
from fractions import Fraction
from functools import wraps
from inspect import signature
from typing import SupportsFloat, TypeGuard, cast

from ._common import Rect


def _is_float32(value: object) -> TypeGuard[SupportsFloat]:
    """Recognize numpy's scalar only when numpy is already loaded."""
    numpy = sys.modules.get("numpy")
    scalar = getattr(numpy, "float32", None)
    return scalar is not None and isinstance(value, scalar)


def _is_sequence(value: object) -> TypeGuard[Iterable[object]]:
    """Recognize supported sequences and already-loaded NumPy arrays."""
    numpy = sys.modules.get("numpy")
    array = getattr(numpy, "ndarray", None)
    return (isinstance(value, Sequence) and not isinstance(value, (str, bytes, bytearray))) or (
        array is not None and isinstance(value, array)
    )


def _leaves(value: object) -> list[object]:
    """Collect real values from the structures supported by the binding."""
    if isinstance(value, Rect):
        return [value.x0, value.x1, value.y0, value.y1]
    if _is_sequence(value):
        return [leaf for part in value for leaf in _leaves(part)]
    return [] if value is None else [value]


def _integer(value: int) -> float:
    """Convert an integer only if its value survives the conversion exactly."""
    result = float(value)
    if int(result) != value:
        message = "integer is not exactly representable as a float"
        raise ValueError(message)
    return result


def _real(value: object) -> object:
    """Convert exact inputs with the same checked steps as the rounded ratio form."""
    if isinstance(value, int):
        return _integer(value)
    if isinstance(value, Fraction):
        if value.denominator == 1:
            return _integer(value.numerator)
        return _integer(value.numerator) / _integer(value.denominator)
    return float(value) if _is_float32(value) else value


def _map(value: object, *, single: bool) -> object:
    """Preserve supported argument shapes while checking their numeric values."""
    if isinstance(value, Rect):
        return Rect(*[cast("float", _map(v, single=single)) for v in _leaves(value)])
    if _is_sequence(value):
        return [_map(v, single=single) for v in value]
    result = _real(value)
    if (
        single
        and isinstance(result, float)
        and math.isfinite(result)
        and abs(result) > float.fromhex("0x1.fffffep+127")
    ):
        message = "value is outside the range of f32"
        raise OverflowError(message)
    return result


def _make(
    plain: Callable,
    narrow: Callable,
    real_names: tuple[str, ...],
    *,
    f32: bool,
) -> Callable:
    """Build one dispatcher while preserving the backend signature and metadata."""
    forced_single = plain is narrow
    sig = signature(plain)

    @wraps(plain)
    def dispatch(*args: object, **kwargs: object) -> object:
        bound = sig.bind(*args, **kwargs)
        values = [
            leaf for n, v in bound.arguments.items() if n in real_names for leaf in _leaves(v)
        ]
        if any(isinstance(v, bool) for v in values):
            message = "bool is not a real argument"
            raise TypeError(message)
        single = forced_single or (f32 and bool(values) and all(_is_float32(v) for v in values))
        exact = any(isinstance(v, (int, Fraction)) for v in values)
        # Leave plain float calls and measured objects with the existing backend.
        if exact or single or any(_is_float32(v) for v in values):
            for name in real_names:
                if name in bound.arguments:
                    bound.arguments[name] = _map(bound.arguments[name], single=single)
        return (narrow if single else plain)(*bound.args, **bound.kwargs)

    return dispatch


def _install(
    exports: dict[str, object], forms: dict[str, tuple[tuple[str, ...], bool, bool]]
) -> None:
    """Install generated form selections over the existing native functions."""
    for name, (reals, f32, _ratio) in forms.items():
        plain, narrow = exports[name], exports[name + "_f32"]
        if not callable(plain) or not callable(narrow):
            message = f"{name}: number forms require callable backends"
            raise TypeError(message)
        exports[name] = _make(plain, narrow, reals, f32=f32)
        exports[name + "_f32"] = _make(narrow, narrow, reals, f32=f32)
