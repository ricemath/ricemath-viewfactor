# Copyright (c) 2026 Kevin J. Rice
"""Translate C status and caller-owned details into Python exceptions."""

from typing import Final

from . import _common
from ._common import ErrorKind  # one class object per name, re-exported
from ._native import LIB, Detail

__all__ = [
    "ERRORS",
    "ErrorKind",
    "InvalidInputError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
    "ViewfactorError",
    "check",
]

KINDS: Final[str] = _common.KINDS


class ViewfactorError(Exception):
    """A C failure with the original status, field, reason and numeric detail."""

    status: int
    kind_name: str
    name: str
    reason: str

    @property
    def kind(self) -> int:
        """The low-byte status kind."""
        return self._kind

    @property
    def position(self) -> int | None:
        """The one-based input position encoded in the status, if present."""
        return self._position

    def __init__(self, status: int, detail: Detail) -> None:
        """Copy the detail so later calls cannot change the exception."""
        self.status = status
        self._kind = status & 255
        self.kind_name = LIB.rm_viewfactor_error_kind_name(status).decode()
        self.name, self.reason = detail.field.decode(), detail.reason.decode()
        self._position = (status >> 8) - 1 if status >> 8 else None
        for bit, spec in enumerate(Detail._fields_[2:7]):
            field = spec[0]
            setattr(self, field, getattr(detail, field) if detail.set & (1 << bit) else None)
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


class InvalidInputError(ViewfactorError, ValueError):
    """Kind 1: an input is outside the domain of the function."""


class NoValueError(ViewfactorError, ArithmeticError):
    """Kind 2: the function has no value for these inputs."""


class NullPointerError(ViewfactorError, ValueError):
    """Kind 3: a required pointer was null."""


class PanicError(ViewfactorError, ArithmeticError):
    """Kind 4: the core panicked."""


class UnknownError(ViewfactorError, Exception):
    """Kind 5: an unclassified failure."""


ERRORS: dict[int, type[ViewfactorError]] = {
    ErrorKind.INVALID_INPUT: InvalidInputError,
    ErrorKind.NO_VALUE: NoValueError,
    ErrorKind.NULL_POINTER: NullPointerError,
    ErrorKind.PANIC: PanicError,
    ErrorKind.UNKNOWN_ERROR: UnknownError,
}


def check(code: int, detail: Detail) -> None:
    """Raise the exception corresponding to a nonzero status."""
    if code != ErrorKind.OK:
        raise ERRORS.get(code & 255, ERRORS[ErrorKind.UNKNOWN_ERROR])(code, detail)
