"""Vulture whitelist for public exception properties consumed by package users."""

from pyrmathviewfactor._errors import ViewfactorError

_ = (ViewfactorError.kind, ViewfactorError.position)
