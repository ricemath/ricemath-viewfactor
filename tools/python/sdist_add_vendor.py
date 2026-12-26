"""Check that the Python source package holds the checked shared number crate.

Usage: sdist_add_vendor.py <folder with the .tar.gz> <vendor folder>

This script adds nothing to the package. maturin packs the folder named by the path dependency
`ricemath-core` in python/pyo3/Cargo.toml (vendor/generated/num-core) by itself. The script stops
with an error when the package has no vendor/generated/num-core/Cargo.toml, or when a file in that
folder of the package differs from the same file in the vendor folder. Standard library only.
"""

import sys
import tarfile
from pathlib import Path

dist = Path(sys.argv[1])
vendor = Path(sys.argv[2]).resolve()
archives = sorted(dist.glob("pyrmathviewfactor-*.tar.gz"))
if len(archives) != 1:
    raise SystemExit("sdist_add_vendor: expected one source package")
archive = archives[0]
rel = "vendor/generated/num-core"
with tarfile.open(archive) as tar:
    top = tar.getmembers()[0].name.split("/", 1)[0]
    packed = {}
    for m in tar.getmembers():
        prefix = f"{top}/{rel}/"
        if m.isfile() and m.name.startswith(prefix):
            packed[m.name[len(prefix):]] = tar.extractfile(m).read()

if "Cargo.toml" not in packed:
    raise SystemExit(f"sdist_add_vendor: ERROR: the source package has no {rel}/Cargo.toml")
for path in sorted(vendor.rglob("*")):
    if path.is_symlink() or not path.is_file():
        continue
    key = path.relative_to(vendor).as_posix()
    if key not in packed:
        # maturin leaves out files that cargo package excludes, such as SNAPSHOT: not an error here
        continue
    if packed[key] != path.read_bytes():
        raise SystemExit(f"sdist_add_vendor: ERROR: {rel}/{key} in the source package differs from the vendor folder")
