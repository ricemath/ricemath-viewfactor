# Copyright (c) 2026 Kevin J. Rice
"""Build the public geometry functions from one signature table."""

import ast
import ctypes as ct
import operator
from collections.abc import Callable
from dataclasses import make_dataclass
from inspect import Parameter, Signature
from pathlib import Path

from ._errors import check
from ._native import KINDS, LIB, RECTS, Detail

Rect = make_dataclass("Rect", [(p, float) for p in ("x0", "x1", "y0", "y1")], frozen=True)

# The stub is the single source of public parameter names.
FUNCTIONS = {
    node.name: " ".join(arg.arg for arg in node.args.args)
    for node in ast.parse(Path(__file__).with_name("__init__.pyi").read_text()).body
    if isinstance(node, ast.FunctionDef) and not node.name.endswith("_f32")
}


def prepare(name: str, values: list, typ: type) -> list:
    """Convert fixed points, slices and unsigned counts to C storage."""
    if name == "shielded_plates_exchange":
        values[3] = operator.index(values[3])
        if not 0 <= values[3] <= 0xFFFFFFFF:
            message = "shields must fit uint32"
            raise OverflowError(message)
    if name == "sphere_to_triangle":
        if any(len(v) != 3 for v in values):
            message = "points must have three coordinates"
            raise ValueError(message)
        values = [(typ * 3)(*v) for v in values]
    if name == "summation_remainder":
        values = [(typ * len(values[0]))(*values[0]), len(values[0])]
    return values


def enclosure(native: Callable, values: list, typ: type) -> None:
    """Call the enclosure solver and copy workspace and heat flows back."""
    targets = values[-2:]
    n = operator.index(values[0])
    if not 0 <= n <= ct.c_size_t(-1).value:
        message = "n must fit size_t"
        raise OverflowError(message)
    buffers = [(typ * len(v))(*v) for v in values[1:]]
    values = [n, *[item for v in buffers for item in (v, len(v))]]
    detail = Detail()
    check(native(*values, ct.byref(detail)), detail)
    for target, buffer in zip(targets, buffers[-2:], strict=True):
        target[:] = buffer[:]


def make(name: str, parameters: str, *, single: bool) -> Callable[..., float]:
    """Create a checked call with the core's parameter names and C precision."""
    kind = Parameter.POSITIONAL_OR_KEYWORD
    signature = Signature([Parameter(p, kind) for p in parameters.split()], return_annotation=float)
    typ = ct.c_float if single else ct.c_double
    public_name = name + ("_f32" if single else "")
    native = getattr(LIB, "rm_viewfactor_" + public_name)

    if name in {
        "two_surface_exchange",
        "reradiating_exchange",
        "sphere_to_parallel_rectangle_offset",
        "sphere_to_coaxial_annulus",
        "parallel_cylinders_unequal",
        "shielded_plates_exchange",
        "sphere_to_triangle",
        "gray_enclosure_heat_flows",
    }:
        codes = {
            "shielded_plates_exchange": "ddduDe",
            "sphere_to_triangle": "DDDDe",
            "gray_enclosure_heat_flows": "sDsDsDsDsDsDse",
        }
        code = codes.get(name, "d" * len(parameters.split()) + "De")
        if single:
            code = code.translate(str.maketrans("dD", "fF"))
        native.restype, native.argtypes = ct.c_int32, [KINDS.get(k, ct.c_uint32) for k in code]

    def function(*args: float | Rect, **kwargs: float | Rect) -> float:
        bound = signature.bind(*args, **kwargs)
        values = [
            ct.byref(RECTS[typ](v.x0, v.x1, v.y0, v.y1)) if isinstance(v, Rect) else v
            for v in bound.arguments.values()
        ]
        if name == "gray_enclosure_heat_flows":
            enclosure(native, values, typ)
            return None
        values = prepare(name, values, typ)
        out, detail = typ(), Detail()
        check(native(*values, ct.byref(out), ct.byref(detail)), detail)
        return out.value

    function.__dict__.update(__signature__=signature)
    function.__name__ = public_name
    function.__doc__ = f"View factor: {name}{signature}."
    return function
