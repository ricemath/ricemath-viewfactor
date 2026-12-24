# Copyright (c) 2026 Kevin J. Rice
"""Accept numbers with an uncertainty: any object with the attributes `nominal` and `std_dev`.

The plain path runs first. These attributes are looked for only when an argument is not a number.
The package does not import any uncertainty library: the result is built with the operators of the
caller's objects, as `value + sum(g[i] * (x[i] - x[i].nominal))`, so the correlations between the
inputs of the caller stay in the result.
"""

import ctypes as ct
import warnings
from collections.abc import Callable, Iterable, Sequence

from ._common import NearLimitWarning, Rect
from ._errors import ERRORS, check
from ._native import LIB, Detail

NOTE_NEAR_LIMIT, NOTE_UNAVAILABLE = 1, 2
RECT_FIELDS = ("x0", "x1", "y0", "y1")
BATCH = ("summation_remainder", "sphere_to_triangle", "gray_enclosure_heat_flows")


def is_uncertain(value: object) -> bool:
    """Tell whether an object that is not a plain number has `nominal` and `std_dev`."""
    if isinstance(value, (int, float)):
        return False
    return hasattr(value, "nominal") and hasattr(value, "std_dev")


def scan(name: str, values: Iterable[object]) -> bool:
    """Return True when an argument is uncertain; reject uncertain numbers in batch arrays."""
    found = False
    for value in values:
        if isinstance(value, Rect):
            found = scan(name, [getattr(value, f) for f in RECT_FIELDS]) or found
        elif isinstance(value, Sequence) and not isinstance(value, str):
            if any(
                is_uncertain(item) or isinstance(item, Sequence) and scan(name, item)
                for item in value
            ):
                message = f"{name}: an array takes plain numbers, not numbers with an uncertainty"
                raise TypeError(message)
        else:
            found = is_uncertain(value) or found
    return found


def propagate_function(name: str, *, single: bool) -> Callable | None:
    """Find the C function with the ending _propagate; None when the function has none."""
    suffix = "_f32" if single else ""
    native = getattr(LIB, f"rm_viewfactor_{name}_propagate{suffix}", None)
    if native is None:
        return None
    typ = ct.c_float if single else ct.c_double
    pointer = ct.POINTER(typ)
    tail = [pointer, pointer, ct.POINTER(ct.c_int32), pointer, ct.POINTER(Detail)]
    head = [pointer, pointer, pointer] + (
        [ct.c_uint32] if name == "shielded_plates_exchange" else []
    )
    native.restype, native.argtypes = ct.c_int32, head + tail
    return native


def correlation(items: list[tuple[str, object, float, float]]) -> object | None:
    """Build the correlation matrix from the covariance function of the type, or None."""
    count = len(items)
    rows = [[1.0 if i == j else 0.0 for j in range(count)] for i in range(count)]
    used = False
    for i in range(count):
        for j in range(i + 1, count):
            first, second = items[i][1], items[j][1]
            sigma = items[i][3] * items[j][3]
            if first is second and sigma > 0:
                rows[i][j] = rows[j][i] = 1.0
                used = True
            elif sigma > 0 and is_uncertain(first) and is_uncertain(second):
                covariance = getattr(first, "covariance", None)
                if callable(covariance):
                    rows[i][j] = rows[j][i] = float(covariance(second)) / sigma
                    used = used or rows[i][j] != 0.0
    return rows if used else None


def call(
    name: str,
    native: Callable,
    typ: type,
    arguments: dict[str, object],
    shields: int | None,
) -> object:
    """Run the _propagate function and build the uncertain result from the caller's operators."""
    items: list[tuple[str, object, float, float]] = []
    for label, value in arguments.items():
        parts = (
            [(f"{label}.{f}", getattr(value, f)) for f in RECT_FIELDS]
            if isinstance(value, Rect)
            else [(label, value)]
        )
        for part_label, part in parts:
            if is_uncertain(part):
                items.append(
                    (part_label, part, float(part.nominal), float(part.std_dev))
                )  # pyright: ignore[reportAttributeAccessIssue] -- checked by is_uncertain
            else:
                items.append((part_label, part, float(part), 0.0))  # pyright: ignore[reportArgumentType] -- a bad type raises TypeError
    count = len(items)
    matrix = correlation(items)
    values = (typ * count)(*[it[2] for it in items])
    sigmas = (typ * count)(*[it[3] for it in items])
    corr = (
        None
        if matrix is None
        else (typ * (count * count))(*[x for row in matrix for x in row])
    )
    out, std, note, grad = typ(), typ(), ct.c_int32(), (typ * count)()
    detail = Detail()
    extra = [] if shields is None else [shields]
    code = native(
        values,
        sigmas,
        corr,
        *extra,
        ct.byref(out),
        ct.byref(std),
        ct.byref(note),
        grad,
        ct.byref(detail),
    )
    check(code, detail)
    if note.value:
        position = (note.value >> 8) - 1
        label = items[position][0] if 0 <= position < count else None
        if note.value & 255 == NOTE_UNAVAILABLE:
            LIB.rm_viewfactor_note_text.restype = ct.c_char_p
            text = LIB.rm_viewfactor_note_text(ct.c_int32(note.value))
            detail.field, detail.reason = (
                (label or "").encode()[:31],
                (text or b"unavailable")[:127],
            )
            raise ERRORS[2](2, detail)
        where = f" at input {label}" if label else ""
        warnings.warn(
            NearLimitWarning(f"{name}: near a limit of the range{where}"), stacklevel=4
        )
    total = None
    for index, (_, value, _, sigma) in enumerate(items):
        if is_uncertain(value):
            term = grad[index] * (value - value.nominal)  # pyright: ignore[reportAttributeAccessIssue] -- checked by is_uncertain
            total = term if total is None else total + term
    return out.value if total is None else out.value + total
