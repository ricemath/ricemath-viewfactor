#!/usr/bin/env python3
"""Check that every wheel contains the current project licence files."""

from __future__ import annotations

import sys
import zipfile
from pathlib import Path

LICENCE_NAMES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")


def normalized(data: bytes) -> bytes:
    return data.replace(b"\r\n", b"\n").replace(b"\r", b"\n")


def check(folder: Path, root: Path = Path.cwd()) -> None:
    expected = {}
    for name in LICENCE_NAMES:
        path = root / name
        if not path.is_file():
            raise ValueError(f"missing licence file at repository root: {path}")
        expected[name] = normalized(path.read_bytes())

    wheels = sorted(folder.glob("*.whl"))
    if not wheels:
        raise ValueError(f"no wheel files found in {folder}")
    for wheel in wheels:
        with zipfile.ZipFile(wheel) as archive:
            names = set(archive.namelist())
            licence_dirs = {
                name.rsplit("/", 1)[0]
                for name in names
                if name.endswith(".dist-info/licenses/" + LICENCE_NAMES[0])
            }
            if not licence_dirs:
                raise ValueError(f"{wheel} has no .dist-info/licenses/ directory")
            for directory in sorted(licence_dirs):
                for name, contents in expected.items():
                    member = f"{directory}/{name}"
                    if member not in names:
                        raise ValueError(f"{wheel} is missing {member}")
                    if normalized(archive.read(member)) != contents:
                        raise ValueError(f"{wheel} has stale or changed {member}")


def main() -> int:
    if len(sys.argv) != 2:
        print(f"usage: {Path(sys.argv[0]).name} FOLDER", file=sys.stderr)
        return 2
    try:
        check(Path(sys.argv[1]))
    except (OSError, ValueError, zipfile.BadZipFile) as exc:
        print(f"wheel licence check failed: {exc}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
