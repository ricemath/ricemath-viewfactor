# Copyright (c) 2026 Kevin J. Rice
"""Build the public geometry functions from one signature table."""

import ast
import ctypes as ct
from collections.abc import Callable
from dataclasses import dataclass
from inspect import Parameter, Signature
from pathlib import Path

from ._errors import check
from ._native import LIB, RECTS, Detail


@dataclass(frozen=True)
class Rect:
    """Rectangle bounds in its plane."""

    x0: float
    x1: float
    y0: float
    y1: float


# The stub is the single source of public parameter names.
FUNCTIONS = {
    node.name: " ".join(arg.arg for arg in node.args.args)
    for node in ast.parse(Path(__file__).with_name("__init__.pyi").read_text()).body
    if isinstance(node, ast.FunctionDef) and not node.name.endswith("_f32")
}


def make(name: str, parameters: str, *, single: bool) -> Callable[..., float]:
    """Create a checked call with the core's parameter names and C precision."""
    parameters_list = []
    for p in parameters.split():
        annotation = Rect if p in ("r1", "r2") and "rectangles_offset" in name else float
        parameters_list.append(Parameter(p, Parameter.POSITIONAL_OR_KEYWORD, annotation=annotation))
    signature = Signature(parameters_list, return_annotation=float)
    typ = ct.c_float if single else ct.c_double
    public_name = name + ("_f32" if single else "")
    native = getattr(LIB, "rm_viewfactor_" + public_name)

    def function(*args: float | Rect, **kwargs: float | Rect) -> float:
        bound = signature.bind(*args, **kwargs)
        values = [
            ct.byref(RECTS[typ](v.x0, v.x1, v.y0, v.y1)) if isinstance(v, Rect) else v
            for v in bound.arguments.values()
        ]
        out, detail = typ(), Detail()
        check(native(*values, ct.byref(out), ct.byref(detail)), detail)
        return out.value

    function.__dict__.update(__signature__=signature)
    function.__name__ = public_name
    function.__doc__ = f"View factor: {name}{signature}."
    return function
