# Copyright (c) 2026 Kevin J. Rice
"""Print the same lines as capi/examples/example.c through the Python package."""

import sys

import ricemath_viewfactor as vf


def line(text: str) -> None:
    """Write one output line."""
    sys.stdout.write(text + "\n")


opposite = vf.parallel_rectangles(1, 1, 1)
line(f"opposite: {opposite:.15g}")
side = vf.perpendicular_rectangles(1, 1, 1)
line(f"four sides: {4 * side:.15g}")
known = [opposite] + [side] * 4
line(f"cube remainder: {vf.summation_remainder(known):.15g}")
line(f"reciprocity: {vf.reciprocity(0.2, 1, 4):.15g}")
offset = vf.parallel_rectangles_offset(vf.Rect(0, 2, 0, 3), vf.Rect(1, 4, 2, 6), 0.5)
line(f"offset rectangles: {offset:.15g}")
line(f"disks f32: {vf.coaxial_disks_f32(1, 1, 1):.6g}")
try:
    vf.concentric_spheres(2, 1)
except vf.ViewfactorError as error:
    line(
        f"error: {error.status} kind: {error.kind} position: {error.position}"
        f" name: {error.kind_name} field: {error.name} reason: {error.reason}"
    )
