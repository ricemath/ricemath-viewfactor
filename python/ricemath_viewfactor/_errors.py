# Copyright (c) 2026 Kevin J. Rice
"""Translate C status and caller-owned details into Python exceptions."""

from enum import IntEnum

from ._native import LIB, Detail

EXPORTS = (
    "ErrorKind",
    "InvalidInputError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
    "ViewfactorError",
)
ErrorKind = IntEnum(
    "ErrorKind",
    "OK INVALID_INPUT NO_VALUE NULL_POINTER PANIC UNKNOWN_ERROR",
    start=0,
)


class ViewfactorError(Exception):
    """A C failure with the original status, field, reason and numeric detail."""

    def __init__(self, status: int, detail: Detail) -> None:
        """Copy the detail so later calls cannot change the exception."""
        self.status, self.kind = status, ErrorKind(status & 255)
        self.kind_name = LIB.rm_viewfactor_error_kind_name(status).decode()
        self.name, self.reason = detail.field.decode(), detail.reason.decode()
        self.position = (status >> 8) - 1 if status >> 8 else None
        for bit, field in enumerate(
            ("expected", "found", "index", "expected_value", "found_value"),
        ):
            setattr(self, field, getattr(detail, field) if detail.set & (1 << bit) else None)
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


InvalidInputError = type("InvalidInputError", (ViewfactorError, ValueError), {})
NoValueError = type("NoValueError", (ViewfactorError, ArithmeticError), {})
NullPointerError = type("NullPointerError", (ViewfactorError, ValueError), {})
PanicError = type("PanicError", (ViewfactorError, ArithmeticError), {})
UnknownError = type("UnknownError", (ViewfactorError,), {})


def check(code: int, detail: Detail) -> None:
    """Raise the exception corresponding to a nonzero status."""
    if code:
        errors = {1: InvalidInputError, 2: NoValueError, 3: NullPointerError, 4: PanicError}
        raise errors.get(code & 255, UnknownError)(code, detail)
