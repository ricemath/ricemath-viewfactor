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
        ("code", ct.c_int32), ("set", ct.c_uint32),
        ("expected", ct.c_uint64), ("found", ct.c_uint64), ("index", ct.c_uint64),
        ("expected_value", ct.c_double), ("found_value", ct.c_double),
        ("field", ct.c_char * 32), ("reason", ct.c_char * 128),
    ]


RECTS = {
    typ: type("NativeRect", (ct.Structure,), {"_fields_": [(p, typ) for p in ("x0", "x1", "y0", "y1")]})
    for typ in (ct.c_double, ct.c_float)
}

# Each entry holds the C name and argument kinds, in C export order.
PROTOTYPES = {
    "rm_viewfactor_error_kind": (ct.c_int32, [ct.c_int32]),
    "rm_viewfactor_error_kind_name": (ct.c_char_p, [ct.c_int32]),
    "rm_viewfactor_version": (ct.c_char_p, []),
    "rm_viewfactor_reciprocity": (ct.c_int32, [ct.c_double, ct.c_double, ct.c_double, ct.POINTER(ct.c_double), ct.POINTER(Detail)]),
    "rm_viewfactor_reciprocity_f32": (ct.c_int32, [ct.c_float, ct.c_float, ct.c_float, ct.POINTER(ct.c_float), ct.POINTER(Detail)]),
    "rm_viewfactor_parallel_rectangles": (ct.c_int32, [ct.c_double, ct.c_double, ct.c_double, ct.POINTER(ct.c_double), ct.POINTER(Detail)]),
    "rm_viewfactor_parallel_rectangles_f32": (ct.c_int32, [ct.c_float, ct.c_float, ct.c_float, ct.POINTER(ct.c_float), ct.POINTER(Detail)]),
    "rm_viewfactor_perpendicular_rectangles": (ct.c_int32, [ct.c_double, ct.c_double, ct.c_double, ct.POINTER(ct.c_double), ct.POINTER(Detail)]),
    "rm_viewfactor_perpendicular_rectangles_f32": (ct.c_int32, [ct.c_float, ct.c_float, ct.c_float, ct.POINTER(ct.c_float), ct.POINTER(Detail)]),
    "rm_viewfactor_coaxial_disks": (ct.c_int32, [ct.c_double, ct.c_double, ct.c_double, ct.POINTER(ct.c_double), ct.POINTER(Detail)]),
    "rm_viewfactor_coaxial_disks_f32": (ct.c_int32, [ct.c_float, ct.c_float, ct.c_float, ct.POINTER(ct.c_float), ct.POINTER(Detail)]),
    "rm_viewfactor_disk_to_coaxial_annulus": (ct.c_int32, [ct.c_double, ct.c_double, ct.c_double, ct.c_double, ct.POINTER(ct.c_double), ct.POINTER(Detail)]),
    "rm_viewfactor_disk_to_coaxial_annulus_f32": (ct.c_int32, [ct.c_float, ct.c_float, ct.c_float, ct.c_float, ct.POINTER(ct.c_float), ct.POINTER(Detail)]),
    "rm_viewfactor_cylinder_end_to_end": (ct.c_int32, [ct.c_double, ct.c_double, ct.POINTER(ct.c_double), ct.POINTER(Detail)]),
    "rm_viewfactor_cylinder_end_to_end_f32": (ct.c_int32, [ct.c_float, ct.c_float, ct.POINTER(ct.c_float), ct.POINTER(Detail)]),
    "rm_viewfactor_cylinder_end_to_side": (ct.c_int32, [ct.c_double, ct.c_double, ct.POINTER(ct.c_double), ct.POINTER(Detail)]),
    "rm_viewfactor_cylinder_end_to_side_f32": (ct.c_int32, [ct.c_float, ct.c_float, ct.POINTER(ct.c_float), ct.POINTER(Detail)]),
    "rm_viewfactor_cylinder_side_to_end": (ct.c_int32, [ct.c_double, ct.c_double, ct.POINTER(ct.c_double), ct.POINTER(Detail)]),
    "rm_viewfactor_cylinder_side_to_end_f32": (ct.c_int32, [ct.c_float, ct.c_float, ct.POINTER(ct.c_float), ct.POINTER(Detail)]),
    "rm_viewfactor_cylinder_side_to_self": (ct.c_int32, [ct.c_double, ct.c_double, ct.POINTER(ct.c_double), ct.POINTER(Detail)]),
    "rm_viewfactor_cylinder_side_to_self_f32": (ct.c_int32, [ct.c_float, ct.c_float, ct.POINTER(ct.c_float), ct.POINTER(Detail)]),
    "rm_viewfactor_sphere_to_coaxial_disk": (ct.c_int32, [ct.c_double, ct.c_double, ct.POINTER(ct.c_double), ct.POINTER(Detail)]),
    "rm_viewfactor_sphere_to_coaxial_disk_f32": (ct.c_int32, [ct.c_float, ct.c_float, ct.POINTER(ct.c_float), ct.POINTER(Detail)]),
    "rm_viewfactor_sphere_to_rectangle_corner": (ct.c_int32, [ct.c_double, ct.c_double, ct.c_double, ct.POINTER(ct.c_double), ct.POINTER(Detail)]),
    "rm_viewfactor_sphere_to_rectangle_corner_f32": (ct.c_int32, [ct.c_float, ct.c_float, ct.c_float, ct.POINTER(ct.c_float), ct.POINTER(Detail)]),
    "rm_viewfactor_concentric_spheres": (ct.c_int32, [ct.c_double, ct.c_double, ct.POINTER(ct.c_double), ct.POINTER(Detail)]),
    "rm_viewfactor_concentric_spheres_f32": (ct.c_int32, [ct.c_float, ct.c_float, ct.POINTER(ct.c_float), ct.POINTER(Detail)]),
    "rm_viewfactor_crossed_strings": (ct.c_int32, [ct.c_double, ct.c_double, ct.c_double, ct.POINTER(ct.c_double), ct.POINTER(Detail)]),
    "rm_viewfactor_crossed_strings_f32": (ct.c_int32, [ct.c_float, ct.c_float, ct.c_float, ct.POINTER(ct.c_float), ct.POINTER(Detail)]),
    "rm_viewfactor_parallel_strips": (ct.c_int32, [ct.c_double, ct.c_double, ct.POINTER(ct.c_double), ct.POINTER(Detail)]),
    "rm_viewfactor_parallel_strips_f32": (ct.c_int32, [ct.c_float, ct.c_float, ct.POINTER(ct.c_float), ct.POINTER(Detail)]),
    "rm_viewfactor_strips_common_edge": (ct.c_int32, [ct.c_double, ct.c_double, ct.c_double, ct.POINTER(ct.c_double), ct.POINTER(Detail)]),
    "rm_viewfactor_strips_common_edge_f32": (ct.c_int32, [ct.c_float, ct.c_float, ct.c_float, ct.POINTER(ct.c_float), ct.POINTER(Detail)]),
    "rm_viewfactor_parallel_strips_offset": (ct.c_int32, [ct.c_double, ct.c_double, ct.c_double, ct.c_double, ct.POINTER(ct.c_double), ct.POINTER(Detail)]),
    "rm_viewfactor_parallel_strips_offset_f32": (ct.c_int32, [ct.c_float, ct.c_float, ct.c_float, ct.c_float, ct.POINTER(ct.c_float), ct.POINTER(Detail)]),
    "rm_viewfactor_parallel_cylinders": (ct.c_int32, [ct.c_double, ct.c_double, ct.POINTER(ct.c_double), ct.POINTER(Detail)]),
    "rm_viewfactor_parallel_cylinders_f32": (ct.c_int32, [ct.c_float, ct.c_float, ct.POINTER(ct.c_float), ct.POINTER(Detail)]),
    "rm_viewfactor_concentric_cylinders": (ct.c_int32, [ct.c_double, ct.c_double, ct.POINTER(ct.c_double), ct.POINTER(Detail)]),
    "rm_viewfactor_concentric_cylinders_f32": (ct.c_int32, [ct.c_float, ct.c_float, ct.POINTER(ct.c_float), ct.POINTER(Detail)]),
    "rm_viewfactor_plane_to_tube_row": (ct.c_int32, [ct.c_double, ct.c_double, ct.POINTER(ct.c_double), ct.POINTER(Detail)]),
    "rm_viewfactor_plane_to_tube_row_f32": (ct.c_int32, [ct.c_float, ct.c_float, ct.POINTER(ct.c_float), ct.POINTER(Detail)]),
    "rm_viewfactor_strip_to_cylinder": (ct.c_int32, [ct.c_double, ct.c_double, ct.c_double, ct.c_double, ct.POINTER(ct.c_double), ct.POINTER(Detail)]),
    "rm_viewfactor_strip_to_cylinder_f32": (ct.c_int32, [ct.c_float, ct.c_float, ct.c_float, ct.c_float, ct.POINTER(ct.c_float), ct.POINTER(Detail)]),
    "rm_viewfactor_element_to_parallel_rectangle": (ct.c_int32, [ct.c_double, ct.c_double, ct.c_double, ct.POINTER(ct.c_double), ct.POINTER(Detail)]),
    "rm_viewfactor_element_to_parallel_rectangle_f32": (ct.c_int32, [ct.c_float, ct.c_float, ct.c_float, ct.POINTER(ct.c_float), ct.POINTER(Detail)]),
    "rm_viewfactor_element_to_perpendicular_rectangle": (ct.c_int32, [ct.c_double, ct.c_double, ct.c_double, ct.POINTER(ct.c_double), ct.POINTER(Detail)]),
    "rm_viewfactor_element_to_perpendicular_rectangle_f32": (ct.c_int32, [ct.c_float, ct.c_float, ct.c_float, ct.POINTER(ct.c_float), ct.POINTER(Detail)]),
    "rm_viewfactor_element_to_coaxial_disk": (ct.c_int32, [ct.c_double, ct.c_double, ct.POINTER(ct.c_double), ct.POINTER(Detail)]),
    "rm_viewfactor_element_to_coaxial_disk_f32": (ct.c_int32, [ct.c_float, ct.c_float, ct.POINTER(ct.c_float), ct.POINTER(Detail)]),
    "rm_viewfactor_element_to_sphere": (ct.c_int32, [ct.c_double, ct.c_double, ct.POINTER(ct.c_double), ct.POINTER(Detail)]),
    "rm_viewfactor_element_to_sphere_f32": (ct.c_int32, [ct.c_float, ct.c_float, ct.POINTER(ct.c_float), ct.POINTER(Detail)]),
    "rm_viewfactor_parallel_rectangles_offset": (ct.c_int32, [ct.POINTER(RECTS[ct.c_double]), ct.POINTER(RECTS[ct.c_double]), ct.c_double, ct.POINTER(ct.c_double), ct.POINTER(Detail)]),
    "rm_viewfactor_summation_remainder": (ct.c_int32, [ct.POINTER(ct.c_double), ct.c_size_t, ct.POINTER(ct.c_double), ct.POINTER(Detail)]),
    "rm_viewfactor_parallel_rectangles_offset_f32": (ct.c_int32, [ct.POINTER(RECTS[ct.c_float]), ct.POINTER(RECTS[ct.c_float]), ct.c_float, ct.POINTER(ct.c_float), ct.POINTER(Detail)]),
    "rm_viewfactor_summation_remainder_f32": (ct.c_int32, [ct.POINTER(ct.c_float), ct.c_size_t, ct.POINTER(ct.c_float), ct.POINTER(Detail)]),
    "rm_viewfactor_coaxial_cylinders_outer_to_inner": (ct.c_int32, [ct.c_double, ct.c_double, ct.c_double, ct.POINTER(ct.c_double), ct.POINTER(Detail)]),
    "rm_viewfactor_coaxial_cylinders_outer_to_inner_f32": (ct.c_int32, [ct.c_float, ct.c_float, ct.c_float, ct.POINTER(ct.c_float), ct.POINTER(Detail)]),
    "rm_viewfactor_coaxial_cylinders_inner_to_outer": (ct.c_int32, [ct.c_double, ct.c_double, ct.c_double, ct.POINTER(ct.c_double), ct.POINTER(Detail)]),
    "rm_viewfactor_coaxial_cylinders_inner_to_outer_f32": (ct.c_int32, [ct.c_float, ct.c_float, ct.c_float, ct.POINTER(ct.c_float), ct.POINTER(Detail)]),
    "rm_viewfactor_coaxial_cylinders_outer_to_self": (ct.c_int32, [ct.c_double, ct.c_double, ct.c_double, ct.POINTER(ct.c_double), ct.POINTER(Detail)]),
    "rm_viewfactor_coaxial_cylinders_outer_to_self_f32": (ct.c_int32, [ct.c_float, ct.c_float, ct.c_float, ct.POINTER(ct.c_float), ct.POINTER(Detail)]),
    "rm_viewfactor_coaxial_cylinders_outer_to_end": (ct.c_int32, [ct.c_double, ct.c_double, ct.c_double, ct.POINTER(ct.c_double), ct.POINTER(Detail)]),
    "rm_viewfactor_coaxial_cylinders_outer_to_end_f32": (ct.c_int32, [ct.c_float, ct.c_float, ct.c_float, ct.POINTER(ct.c_float), ct.POINTER(Detail)]),
    "rm_viewfactor_annulus_to_coaxial_disk": (ct.c_int32, [ct.c_double, ct.c_double, ct.c_double, ct.c_double, ct.POINTER(ct.c_double), ct.POINTER(Detail)]),
    "rm_viewfactor_annulus_to_coaxial_disk_f32": (ct.c_int32, [ct.c_float, ct.c_float, ct.c_float, ct.c_float, ct.POINTER(ct.c_float), ct.POINTER(Detail)]),
    "rm_viewfactor_annulus_to_coaxial_annulus": (ct.c_int32, [ct.c_double, ct.c_double, ct.c_double, ct.c_double, ct.c_double, ct.POINTER(ct.c_double), ct.POINTER(Detail)]),
    "rm_viewfactor_annulus_to_coaxial_annulus_f32": (ct.c_int32, [ct.c_float, ct.c_float, ct.c_float, ct.c_float, ct.c_float, ct.POINTER(ct.c_float), ct.POINTER(Detail)]),
    "rm_viewfactor_element_to_parallel_rectangle_offset": (ct.c_int32, [ct.c_double, ct.c_double, ct.c_double, ct.c_double, ct.c_double, ct.POINTER(ct.c_double), ct.POINTER(Detail)]),
    "rm_viewfactor_element_to_parallel_rectangle_offset_f32": (ct.c_int32, [ct.c_float, ct.c_float, ct.c_float, ct.c_float, ct.c_float, ct.POINTER(ct.c_float), ct.POINTER(Detail)]),
    "rm_viewfactor_element_to_perpendicular_rectangle_offset": (ct.c_int32, [ct.c_double, ct.c_double, ct.c_double, ct.c_double, ct.c_double, ct.POINTER(ct.c_double), ct.POINTER(Detail)]),
    "rm_viewfactor_element_to_perpendicular_rectangle_offset_f32": (ct.c_int32, [ct.c_float, ct.c_float, ct.c_float, ct.c_float, ct.c_float, ct.POINTER(ct.c_float), ct.POINTER(Detail)]),
    "rm_viewfactor_element_to_parallel_disk_offset": (ct.c_int32, [ct.c_double, ct.c_double, ct.c_double, ct.POINTER(ct.c_double), ct.POINTER(Detail)]),
    "rm_viewfactor_element_to_parallel_disk_offset_f32": (ct.c_int32, [ct.c_float, ct.c_float, ct.c_float, ct.POINTER(ct.c_float), ct.POINTER(Detail)]),
    "rm_viewfactor_element_to_parallel_annulus_offset": (ct.c_int32, [ct.c_double, ct.c_double, ct.c_double, ct.c_double, ct.POINTER(ct.c_double), ct.POINTER(Detail)]),
    "rm_viewfactor_element_to_parallel_annulus_offset_f32": (ct.c_int32, [ct.c_float, ct.c_float, ct.c_float, ct.c_float, ct.POINTER(ct.c_float), ct.POINTER(Detail)]),
    "rm_viewfactor_perpendicular_rectangles_offset": (ct.c_int32, [ct.POINTER(RECTS[ct.c_double]), ct.POINTER(RECTS[ct.c_double]), ct.POINTER(ct.c_double), ct.POINTER(Detail)]),
    "rm_viewfactor_perpendicular_rectangles_offset_f32": (ct.c_int32, [ct.POINTER(RECTS[ct.c_float]), ct.POINTER(RECTS[ct.c_float]), ct.POINTER(ct.c_float), ct.POINTER(Detail)]),
}


def load() -> ct.CDLL:
    """Find and configure the override library or the repository release build."""
    filename = {"darwin": "libricemath_viewfactor_capi.dylib", "win32": "ricemath_viewfactor_capi.dll"}
    default = Path(__file__).resolve().parents[2] / "target/release" / filename.get(
        sys.platform, "libricemath_viewfactor_capi.so",
    )
    override = os.environ.get("RICEMATH_VIEWFACTOR_LIB")
    path = Path(override) if override else default
    if not path.is_file():
        message = f"C library missing: RICEMATH_VIEWFACTOR_LIB={override!r}; default={default}"
        raise LibraryNotFoundError(message)
    library = ct.CDLL(str(path.resolve()))
    for name, (result, args) in PROTOTYPES.items():
        function = getattr(library, name)
        function.restype, function.argtypes = result, args
    return library


LIB = load()
