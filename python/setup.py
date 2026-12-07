# Copyright (c) 2026 Kevin J. Rice
"""Build the C library with cargo and put it in the wheel as pyrmviewfactor/_lib/."""

import os
import shutil
import sys
from pathlib import Path

from setuptools import Distribution, setup
from setuptools.command.bdist_wheel import bdist_wheel
from setuptools.command.build_py import build_py

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
CRATE = "ricemath-viewfactor-capi"


def library_name() -> str:
    """File name of the shared C library on this platform."""
    if sys.platform == "win32":
        return "ricemath_viewfactor_capi.dll"
    if sys.platform == "darwin":
        return "libricemath_viewfactor_capi.dylib"
    return "libricemath_viewfactor_capi.so"


class BuildWithLibrary(build_py):
    """Run cargo, then copy the shared library into the build copy of the package."""

    def run(self) -> None:
        """Build the Python files and add the C library."""
        super().run()
        cargo = shutil.which(os.environ.get("CARGO", "cargo"))
        if cargo is None:
            message = "cargo is not on PATH: it builds the C library of the wheel"
            raise RuntimeError(message)
        # The manifest path makes cargo work in the repository root and its target folder.
        manifest = str(ROOT / "Cargo.toml")
        command = ["build", "--release", "--locked", "--manifest-path", manifest, "-p", CRATE]
        self.spawn([cargo, *command])
        triple = os.environ.get("CARGO_BUILD_TARGET")
        release = ROOT / "target" / triple / "release" if triple else ROOT / "target" / "release"
        source = release / library_name()
        if not source.is_file():
            message = f"cargo did not make {source}"
            raise RuntimeError(message)
        destination = Path(self.build_lib) / "pyrmviewfactor" / "_lib"
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, destination / library_name())


class PlatformWheel(bdist_wheel):
    """Tag the wheel py3-none-<platform>: one C library, any Python 3."""

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag and drop the interpreter and ABI tags."""
        _, _, platform = super().get_tag()
        return "py3", "none", platform


class BinaryDistribution(Distribution):
    """A distribution with a native library, so the wheel is never -any."""

    def has_ext_modules(self) -> bool:
        """Report a native part."""
        return True


setup(
    cmdclass={"build_py": BuildWithLibrary, "bdist_wheel": PlatformWheel},
    distclass=BinaryDistribution,
    options={
        "build": {"build_base": str(ROOT / "target" / "python-build")},
        "egg_info": {"egg_base": str(ROOT / "target" / "python-build")},
    },
)
