"""Add the checked ricemath-core copy to the Python source package.

Usage: sdist_add_vendor.py <folder with the .tar.gz> <vendor folder>

maturin does not pack the folder named by `[patch.crates-io]`. Until version 0.1.3 of
ricemath-core is published, this adds the checked copy to the Python source package, under the
same relative path, so that the package builds offline. Standard library only.
"""

import gzip
import io
import sys
import tarfile
from pathlib import Path

dist = Path(sys.argv[1])
vendor = Path(sys.argv[2]).resolve()
archives = sorted(dist.glob("pyrmathviewfactor-*.tar.gz"))
if len(archives) != 1:
    message = "sdist_add_vendor: expected one source package"
    raise SystemExit(message)
archive = archives[0]
with tarfile.open(archive) as tar:
    members = []
    for m in tar.getmembers():
        handle = tar.extractfile(m) if m.isfile() else None
        members.append((m, handle.read() if handle else None))
top = members[0][0].name.split("/", 1)[0]
rel = "vendor/generated/num-core"
if any(m.name.startswith(f"{top}/{rel}/") for m, _ in members):
    raise SystemExit(0)
buf = io.BytesIO()
with tarfile.open(fileobj=buf, mode="w") as out:
    for member, data in members:
        out.addfile(member, io.BytesIO(data) if data is not None else None)
    for path in sorted(vendor.rglob("*")):
        if path.is_symlink() or not path.is_file():
            continue
        out.add(path, arcname=f"{top}/{rel}/{path.relative_to(vendor).as_posix()}", recursive=False)
with gzip.GzipFile(archive, "wb", mtime=0) as handle:
    handle.write(buf.getvalue())
