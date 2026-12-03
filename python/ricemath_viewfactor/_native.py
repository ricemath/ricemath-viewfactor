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

    _fields_ = list(
        zip(
            [
                "code",
                "set",
                "expected",
                "found",
                "index",
                "expected_value",
                "found_value",
                "field",
                "reason",
            ],
            (
                ct.c_int32,
                ct.c_uint32,
                *(ct.c_uint64,) * 3,
                *(ct.c_double,) * 2,
                ct.c_char * 32,
                ct.c_char * 128,
            ),
            strict=True,
        )
    )


RECTS = {
    typ: type(
        "NativeRect",
        (ct.Structure,),
        {"_fields_": [(p, typ) for p in ("x0", "x1", "y0", "y1")]},
    )
    for typ in (ct.c_double, ct.c_float)
}

# Each entry holds the C name and argument kinds, in C export order.
DECLARATIONS = """\
error_kind i i;error_kind_name c i;version c -;reciprocity i dddDe;parallel_rectangles i dddDe
perpendicular_rectangles i dddDe;coaxial_disks i dddDe;disk_to_coaxial_annulus i ddddDe
cylinder_end_to_end i ddDe;cylinder_end_to_side i ddDe;cylinder_side_to_end i ddDe
cylinder_side_to_self i ddDe;sphere_to_coaxial_disk i ddDe;sphere_to_rectangle_corner i dddDe
concentric_spheres i ddDe;crossed_strings i dddDe;parallel_strips i ddDe
strips_common_edge i dddDe;parallel_strips_offset i ddddDe;parallel_cylinders i ddDe
concentric_cylinders i ddDe;plane_to_tube_row i ddDe;strip_to_cylinder i ddddDe
element_to_parallel_rectangle i dddDe;element_to_perpendicular_rectangle i dddDe
element_to_coaxial_disk i ddDe;element_to_sphere i ddDe;parallel_rectangles_offset i RRdDe
summation_remainder i DsDe;coaxial_cylinders_outer_to_inner i dddDe
coaxial_cylinders_inner_to_outer i dddDe;coaxial_cylinders_outer_to_self i dddDe
coaxial_cylinders_outer_to_end i dddDe;annulus_to_coaxial_disk i ddddDe
annulus_to_coaxial_annulus i dddddDe;element_to_parallel_rectangle_offset i dddddDe
element_to_perpendicular_rectangle_offset i dddddDe;element_to_parallel_disk_offset i dddDe
element_to_parallel_annulus_offset i ddddDe;perpendicular_rectangles_offset i RRDe"""
PROTOTYPES = []
for _name, _result, _args in (line.split() for line in DECLARATIONS.replace("\n", ";").split(";")):
    PROTOTYPES.append((_name, _result, _args.replace("-", "")))
    if _result == "i" and _args.endswith("e"):
        PROTOTYPES.append((_name + "_f32", _result, _args.translate(str.maketrans("dDR", "fFr"))))
# Explicit rectangle and slice declarations interleave their two precisions in C.
PROTOTYPES[51:55] = [PROTOTYPES[i] for i in (51, 53, 52, 54)]

KINDS = dict(
    zip(
        "dfiscDFRre",
        (
            ct.c_double,
            ct.c_float,
            ct.c_int32,
            ct.c_size_t,
            ct.c_char_p,
            ct.POINTER(ct.c_double),
            ct.POINTER(ct.c_float),
            ct.POINTER(RECTS[ct.c_double]),
            ct.POINTER(RECTS[ct.c_float]),
            ct.POINTER(Detail),
        ),
        strict=True,
    )
)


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
        for attribute, value in {
            "restype": KINDS[result],
            "argtypes": [KINDS[k] for k in args],
        }.items():
            setattr(function, attribute, value)
    return library


LIB = load()
