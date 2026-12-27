# Copyright (c) 2026 Kevin J. Rice
"""Names that both layers share and that need no native code: one class object per name."""

import ast
from dataclasses import dataclass
from enum import IntEnum
from pathlib import Path
from typing import Final

KINDS: Final[str] = "OK INVALID_INPUT NO_VALUE NULL_POINTER PANIC UNKNOWN_ERROR"


class ErrorKind(IntEnum):
    """The status kinds of the C ABI; the values are the numbers the library returns."""

    OK = 0
    INVALID_INPUT = 1
    NO_VALUE = 2
    NULL_POINTER = 3
    PANIC = 4
    UNKNOWN_ERROR = 5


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
