# Copyright (c) 2026 Kevin J. Rice
"""Names that both layers share and that need no native code: one class object per name."""

import ast
from dataclasses import dataclass
from enum import IntEnum
from pathlib import Path

KINDS = "OK INVALID_INPUT NO_VALUE NULL_POINTER PANIC UNKNOWN_ERROR"
ErrorKind = IntEnum("ErrorKind", KINDS, start=0)


class LibraryNotFoundError(OSError):
    """The requested C library could not be found."""


class NearLimitWarning(UserWarning):
    """An input is within two standard deviations of the edge of its range."""


@dataclass(frozen=True)
class Rect:
    """Rectangle bounds in a plane."""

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
