# Copyright (c) 2026 Kevin J. Rice
"""Load the C ABI and declare its caller-owned storage."""

import ctypes as ct
import importlib.util
import os
import sys
from pathlib import Path

from ._common import LibraryNotFoundError


class Detail(ct.Structure):
    """Caller-owned error detail: status code, set-bits, then the typed fields."""

    _fields_ = (
        [("code", ct.c_int32), ("set", ct.c_uint32)]
        + [(p, ct.c_uint64) for p in ("expected", "found", "index")]
        + [(p, ct.c_double) for p in ("expected_value", "found_value")]
        + [("field", ct.c_char * 32), ("reason", ct.c_char * 128)]
    )


RECTS = {
    t: type("NativeRect", (ct.Structure,), {"_fields_": [(p, t) for p in ("x0", "x1", "y0", "y1")]})
    for t in (ct.c_double, ct.c_float)
}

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
POLYGON = "DsDsDsddIIDe"
PROTOTYPES = []
for _name, _result, _args in (line.split() for line in DECLARATIONS.replace("\n", ";").split(";")):
    PROTOTYPES.append((_name, _result, _args.replace("-", "")))
    if _result == "i" and _args.endswith("e"):
        PROTOTYPES.append((_name + "_f32", _result, _args.translate(str.maketrans("dDR", "fFr"))))
# Explicit rectangle and slice declarations interleave their two precisions in C.
PROTOTYPES[51:55] = [PROTOTYPES[i] for i in (51, 53, 52, 54)]
PROTOTYPES += [
    ("polygon_view_factor", "i", POLYGON),
    ("polygon_view_factor_f32", "i", POLYGON.translate(str.maketrans("dD", "fF"))),
]

KINDS = {"d": ct.c_double, "f": ct.c_float, "i": ct.c_int32, "s": ct.c_size_t, "c": ct.c_char_p}
PTR = ct.POINTER
KINDS.update({k.upper(): PTR(KINDS[k]) for k in "df"})
KINDS["I"] = ct.c_uint32
KINDS.update(
    R=ct.POINTER(RECTS[ct.c_double]),
    r=ct.POINTER(RECTS[ct.c_float]),
    e=ct.POINTER(Detail),
)


def module_file() -> Path | None:
    """Return the file of the compiled pyo3 module, found without an import; or None."""
    try:
        spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
    except (ImportError, ValueError):
        return None
    if spec is None or not spec.origin or not Path(spec.origin).is_file():
        return None
    return Path(spec.origin)


def load() -> ct.CDLL:
    """Find and configure the override, the wheel copy, the repository build or the module file."""
    suffix = {"darwin": "dylib", "win32": "dll"}.get(sys.platform, "so")
    basename = ("" if sys.platform == "win32" else "lib") + "ricemath_viewfactor_capi." + suffix
    here = Path(__file__).resolve().parent
    bundled = here / "_lib" / basename
    default = here.parents[1] / "target/release" / basename
    override = os.environ.get("RICEMATH_VIEWFACTOR_LIB")
    # The module file holds the C functions too: the last place, for a source package.
    module = module_file()
    installed = next(
        (p for p in (bundled, default, module) if p is not None and p.is_file()), bundled
    )
    path = Path(override) if override else installed
    if not path.is_file():
        message = (
            f"C library missing: RICEMATH_VIEWFACTOR_LIB={override!r}; "
            f"wheel={bundled}; default={default}; pyo3 module file={module}"
        )
        raise LibraryNotFoundError(message)
    library = ct.CDLL(str(path.resolve()))
    for name, result, args in PROTOTYPES:
        function = getattr(library, "rm_viewfactor_" + name)
        function.restype, function.argtypes = KINDS[result], [KINDS[k] for k in args]
    return library


LIB = load()
