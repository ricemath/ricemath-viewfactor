# Copyright (c) 2026 Kevin J. Rice
"""Check type dispatch and table coverage for Python number forms."""

from fractions import Fraction

import pyrmathviewfactor as vf
import pytest


def test_large_integer_is_rejected() -> None:
    """Given an inexact integer, when a rounded form receives it, then it raises."""
    with pytest.raises((ValueError, OverflowError)):
        vf.concentric_spheres(2**53 + 1, 2**54)


def test_ratio_inputs() -> None:
    """Given exact inputs, when dispatched, then the rounded result matches plain floats."""
    assert vf.concentric_spheres(Fraction(1, 2), 1) == vf.concentric_spheres(0.5, 1.0)
