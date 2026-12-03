# Copyright (c) 2026 Kevin J. Rice
"""Load the C ABI and declare its caller-owned storage."""

import ctypes as ct
import os
import sys
from pathlib import Path


class LibraryNotFoundError(OSError):
    """The requested C library could not be found."""


class Detail(ct.Structure):
    """Mirror the C error detail, including its optional numeric fields."""

    _fields_ = [
        ("code", ct.c_int32),
        ("set", ct.c_uint32),
        ("expected", ct.c_uint64),
        ("found", ct.c_uint64),
        ("index", ct.c_uint64),
        ("expected_value", ct.c_double),
        ("found_value", ct.c_double),
        ("field", ct.c_char * 32),
        ("reason", ct.c_char * 128),
    ]


RECTS = {
    typ: type(
        "NativeRect",
        (ct.Structure,),
        {"_fields_": [(p, typ) for p in ("x0", "x1", "y0", "y1")]},
    )
    for typ in (ct.c_double, ct.c_float)
}

# Each entry holds the C name and argument kinds, in C export order.
PROTOTYPES = (
    ("error_kind", "i", "i"),
    ("error_kind_name", "c", "i"),
    ("version", "c", ""),
    ("reciprocity", "i", "dddDe"),
    ("reciprocity_f32", "i", "fffFe"),
    ("parallel_rectangles", "i", "dddDe"),
    ("parallel_rectangles_f32", "i", "fffFe"),
    ("perpendicular_rectangles", "i", "dddDe"),
    ("perpendicular_rectangles_f32", "i", "fffFe"),
    ("coaxial_disks", "i", "dddDe"),
    ("coaxial_disks_f32", "i", "fffFe"),
    ("disk_to_coaxial_annulus", "i", "ddddDe"),
    ("disk_to_coaxial_annulus_f32", "i", "ffffFe"),
    ("cylinder_end_to_end", "i", "ddDe"),
    ("cylinder_end_to_end_f32", "i", "ffFe"),
    ("cylinder_end_to_side", "i", "ddDe"),
    ("cylinder_end_to_side_f32", "i", "ffFe"),
    ("cylinder_side_to_end", "i", "ddDe"),
    ("cylinder_side_to_end_f32", "i", "ffFe"),
    ("cylinder_side_to_self", "i", "ddDe"),
    ("cylinder_side_to_self_f32", "i", "ffFe"),
    ("sphere_to_coaxial_disk", "i", "ddDe"),
    ("sphere_to_coaxial_disk_f32", "i", "ffFe"),
    ("sphere_to_rectangle_corner", "i", "dddDe"),
    ("sphere_to_rectangle_corner_f32", "i", "fffFe"),
    ("concentric_spheres", "i", "ddDe"),
    ("concentric_spheres_f32", "i", "ffFe"),
    ("crossed_strings", "i", "dddDe"),
    ("crossed_strings_f32", "i", "fffFe"),
    ("parallel_strips", "i", "ddDe"),
    ("parallel_strips_f32", "i", "ffFe"),
    ("strips_common_edge", "i", "dddDe"),
    ("strips_common_edge_f32", "i", "fffFe"),
    ("parallel_strips_offset", "i", "ddddDe"),
    ("parallel_strips_offset_f32", "i", "ffffFe"),
    ("parallel_cylinders", "i", "ddDe"),
    ("parallel_cylinders_f32", "i", "ffFe"),
    ("concentric_cylinders", "i", "ddDe"),
    ("concentric_cylinders_f32", "i", "ffFe"),
    ("plane_to_tube_row", "i", "ddDe"),
    ("plane_to_tube_row_f32", "i", "ffFe"),
    ("strip_to_cylinder", "i", "ddddDe"),
    ("strip_to_cylinder_f32", "i", "ffffFe"),
    ("element_to_parallel_rectangle", "i", "dddDe"),
    ("element_to_parallel_rectangle_f32", "i", "fffFe"),
    ("element_to_perpendicular_rectangle", "i", "dddDe"),
    ("element_to_perpendicular_rectangle_f32", "i", "fffFe"),
    ("element_to_coaxial_disk", "i", "ddDe"),
    ("element_to_coaxial_disk_f32", "i", "ffFe"),
    ("element_to_sphere", "i", "ddDe"),
    ("element_to_sphere_f32", "i", "ffFe"),
    ("parallel_rectangles_offset", "i", "RRdDe"),
    ("summation_remainder", "i", "DsDe"),
    ("parallel_rectangles_offset_f32", "i", "rrfFe"),
    ("summation_remainder_f32", "i", "FsFe"),
    ("coaxial_cylinders_outer_to_inner", "i", "dddDe"),
    ("coaxial_cylinders_outer_to_inner_f32", "i", "fffFe"),
    ("coaxial_cylinders_inner_to_outer", "i", "dddDe"),
    ("coaxial_cylinders_inner_to_outer_f32", "i", "fffFe"),
    ("coaxial_cylinders_outer_to_self", "i", "dddDe"),
    ("coaxial_cylinders_outer_to_self_f32", "i", "fffFe"),
    ("coaxial_cylinders_outer_to_end", "i", "dddDe"),
    ("coaxial_cylinders_outer_to_end_f32", "i", "fffFe"),
    ("annulus_to_coaxial_disk", "i", "ddddDe"),
    ("annulus_to_coaxial_disk_f32", "i", "ffffFe"),
    ("annulus_to_coaxial_annulus", "i", "dddddDe"),
    ("annulus_to_coaxial_annulus_f32", "i", "fffffFe"),
    ("element_to_parallel_rectangle_offset", "i", "dddddDe"),
    ("element_to_parallel_rectangle_offset_f32", "i", "fffffFe"),
    ("element_to_perpendicular_rectangle_offset", "i", "dddddDe"),
    ("element_to_perpendicular_rectangle_offset_f32", "i", "fffffFe"),
    ("element_to_parallel_disk_offset", "i", "dddDe"),
    ("element_to_parallel_disk_offset_f32", "i", "fffFe"),
    ("element_to_parallel_annulus_offset", "i", "ddddDe"),
    ("element_to_parallel_annulus_offset_f32", "i", "ffffFe"),
    ("perpendicular_rectangles_offset", "i", "RRDe"),
    ("perpendicular_rectangles_offset_f32", "i", "rrFe"),
)
KINDS = {
    "d": ct.c_double,
    "f": ct.c_float,
    "i": ct.c_int32,
    "s": ct.c_size_t,
    "c": ct.c_char_p,
    "D": ct.POINTER(ct.c_double),
    "F": ct.POINTER(ct.c_float),
    "R": ct.POINTER(RECTS[ct.c_double]),
    "r": ct.POINTER(RECTS[ct.c_float]),
    "e": ct.POINTER(Detail),
}


def load() -> ct.CDLL:
    """Find and configure the override library or the repository release build."""
    filename = {
        "darwin": "libricemath_viewfactor_capi.dylib",
        "win32": "ricemath_viewfactor_capi.dll",
    }
    default = (
        Path(__file__).resolve().parents[2]
        / "target/release"
        / filename.get(
            sys.platform,
            "libricemath_viewfactor_capi.so",
        )
    )
    override = os.environ.get("RICEMATH_VIEWFACTOR_LIB")
    path = Path(override) if override else default
    if not path.is_file():
        message = f"C library missing: RICEMATH_VIEWFACTOR_LIB={override!r}; default={default}"
        raise LibraryNotFoundError(message)
    library = ct.CDLL(str(path.resolve()))
    for name, result, args in PROTOTYPES:
        function = getattr(library, "rm_viewfactor_" + name)
        function.restype, function.argtypes = KINDS[result], [KINDS[k] for k in args]
    return library


LIB = load()
