# Copyright (c) 2026 Kevin J. Rice
"""Build the public geometry functions from one signature table."""

import ctypes as ct
from collections.abc import Callable
from dataclasses import dataclass
from inspect import Parameter, Signature

from ._errors import check
from ._native import LIB, RECTS, Detail


@dataclass(frozen=True)
class Rect:
    """Rectangle bounds in its plane."""

    x0: float
    x1: float
    y0: float
    y1: float


FUNCTIONS = {
    "coaxial_disks": "r1 r2 h",
    "disk_to_coaxial_annulus": "r1 r_inner r_outer h",
    "cylinder_end_to_end": "r h",
    "cylinder_end_to_side": "r h",
    "cylinder_side_to_end": "r h",
    "cylinder_side_to_self": "r h",
    "element_to_parallel_rectangle": "a b c",
    "element_to_perpendicular_rectangle": "a b c",
    "element_to_coaxial_disk": "r h",
    "element_to_sphere": "r d",
    "parallel_rectangles_offset": "r1 r2 z",
    "coaxial_cylinders_outer_to_inner": "r_inner r_outer l",
    "coaxial_cylinders_inner_to_outer": "r_inner r_outer l",
    "coaxial_cylinders_outer_to_self": "r_inner r_outer l",
    "coaxial_cylinders_outer_to_end": "r_inner r_outer l",
    "annulus_to_coaxial_disk": "r_inner r_outer r2 h",
    "annulus_to_coaxial_annulus": "r1_inner r1_outer r2_inner r2_outer h",
    "element_to_parallel_rectangle_offset": "x0 x1 y0 y1 c",
    "element_to_perpendicular_rectangle_offset": "d y0 y1 z0 z1",
    "element_to_parallel_disk_offset": "r h e",
    "element_to_parallel_annulus_offset": "r_inner r_outer h e",
    "perpendicular_rectangles_offset": "r1 r2",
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
    setattr(function, "__doc__", f"View factor: {name}{signature}.")
    return function
