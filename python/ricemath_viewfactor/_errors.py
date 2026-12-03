# Copyright (c) 2026 Kevin J. Rice
"""Translate C status and caller-owned details into Python exceptions."""

from enum import IntEnum

from ._native import LIB, Detail


class ErrorKind(IntEnum):
    """The stable C status kinds."""

    OK = 0
    INVALID_INPUT = 1
    NO_VALUE = 2
    NULL_POINTER = 3
    PANIC = 4
    UNKNOWN_ERROR = 5


class ViewfactorError(Exception):
    """A C failure with the original status, field, reason and numeric detail."""

    def __init__(self, status: int, detail: Detail) -> None:
        """Copy the detail so later calls cannot change the exception."""
        self.status, self.kind = status, status & 255
        self.kind_name = LIB.rm_viewfactor_error_kind_name(status).decode()
        self.name, self.reason = detail.field.decode(), detail.reason.decode()
        self.position = (status >> 8) - 1 if status >> 8 else None
        for bit, field in enumerate(
            ("expected", "found", "index", "expected_value", "found_value"),
        ):
            setattr(self, field, getattr(detail, field) if detail.set & (1 << bit) else None)
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


class InvalidInputError(ViewfactorError, ValueError):
    """An invalid geometry argument."""


class NoValueError(ViewfactorError, ArithmeticError):
    """A numerical failure."""


class NullPointerError(ViewfactorError, ValueError):
    """A required C pointer was null."""


class PanicError(ViewfactorError, ArithmeticError):
    """The C boundary caught a panic."""


class UnknownError(ViewfactorError):
    """The C boundary returned an unknown error."""


def check(code: int, detail: Detail) -> None:
    """Raise the exception corresponding to a nonzero status."""
    if code:
        errors = {1: InvalidInputError, 2: NoValueError, 3: NullPointerError, 4: PanicError}
        raise errors.get(code & 255, UnknownError)(code, detail)
