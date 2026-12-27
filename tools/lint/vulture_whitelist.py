"""Vulture whitelist for public exception properties consumed by package users."""

# These attributes are populated at runtime from the C error detail struct.
# Keep their names here without importing the package into the lint tool.
kind = 0
position = None
