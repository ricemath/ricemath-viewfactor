"""Check a NuGet package of RiceMath.Viewfactor (standard library only, no network).

Usage: python3 -I csharp/tools/check_nuget_package.py PACKAGE CARGO_TOML RID
It checks that the nuspec has the licence, the readme, the repository and the version of
Cargo.toml, that the package has no dependency on another package, and that the C library
of RID is in runtimes/RID/native/.
"""

import re
import sys
import zipfile
from pathlib import Path


def main(argv: list[str]) -> int:
    """Return 0 when the package is good, 1 when it is not."""
    if len(argv) != 3:
        print("usage: check_nuget_package.py PACKAGE CARGO_TOML RID", file=sys.stderr)
        return 2
    package, cargo, rid = argv
    with Path(cargo).open(encoding="utf-8") as handle:
        found = re.search(r'(?m)^version = "([^"]+)"', handle.read())
    version = found.group(1) if found else ""
    with zipfile.ZipFile(package) as archive:
        names = archive.namelist()
        spec_names = [n for n in names if n.endswith(".nuspec")]
        spec = archive.read(spec_names[0]).decode("utf-8") if spec_names else ""
    checks = {
        "id": "<id>RiceMath.Viewfactor</id>" in spec,
        "version equal to Cargo.toml": version != ""
        and f"<version>{version}</version>" in spec,
        "licence": '<license type="expression">MIT OR Apache-2.0</license>' in spec,
        "readme": "<readme>README.md</readme>" in spec and "README.md" in names,
        "repository": 'url="https://github.com/ricemath/ricemath-viewfactor"' in spec,
        "project url": "<projectUrl>https://ricemath.com/</projectUrl>" in spec,
        "no dependency": "<dependency " not in spec,
        "documentation": "lib/net10.0/RiceMath.Viewfactor.xml" in names,
        "native library": any(
            n.startswith(f"runtimes/{rid}/native/") and not n.endswith("/")
            for n in names
        ),
    }
    errors = [
        f"{package}: missing or wrong: {key}" for key, ok in checks.items() if not ok
    ]
    for error in errors:
        print(error, file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
