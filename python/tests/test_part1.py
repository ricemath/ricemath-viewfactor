"""Contract checks for the ctypes package."""

import ricemath_viewfactor as vf


def test_package_exists() -> None:
    """Given the package, importing exposes the first cylinder function."""
    assert callable(vf.cylinder_end_to_end)
