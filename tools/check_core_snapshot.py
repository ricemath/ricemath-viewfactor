"""Check a vendor folder against its SNAPSHOT file (standard library only).

Usage: check_core_snapshot.py [folder]   (default: vendor/generated/num-core)
       check_core_snapshot.py --self-test

Each `file <sha256> <path>` line of SNAPSHOT is checked. A missing, extra, changed or linked file
is an error that names the file.
"""

import hashlib
import pathlib
import shutil
import sys

DEFAULT = pathlib.Path("vendor/generated/num-core")


def read_expected(snap: pathlib.Path) -> dict[str, str]:
    """Return path -> sha256 from the `file` lines of SNAPSHOT."""
    expected = {}
    for line in snap.read_text(encoding="utf-8").splitlines():
        parts = line.split(" ")
        if parts[0] == "file" and len(parts) >= 3:
            expected[" ".join(parts[2:])] = parts[1]
    return expected


def scan(folder: pathlib.Path) -> tuple[set[str], list[str]]:
    """Return the regular files below the folder and an error for each link."""
    found = set()
    errors = []
    for path in sorted(folder.rglob("*")):
        rel = path.relative_to(folder).as_posix()
        if path.is_symlink():
            errors.append(f"{rel}: linked file")
        elif path.is_file() and rel != "SNAPSHOT":
            found.add(rel)
    return found, errors


def check(folder: pathlib.Path) -> list[str]:
    """Return a list of error texts for the folder."""
    snap = folder / "SNAPSHOT"
    if snap.is_symlink() or not snap.is_file():
        return [f"{snap}: SNAPSHOT is missing"]
    expected = read_expected(snap)
    found, errors = scan(folder)
    errors.extend(f"{rel}: missing" for rel in sorted(set(expected) - found))
    errors.extend(f"{rel}: extra file" for rel in sorted(found - set(expected)))
    errors.extend(
        f"{rel}: changed"
        for rel in sorted(found & set(expected))
        if hashlib.sha256((folder / rel).read_bytes()).hexdigest() != expected[rel]
    )
    return errors


def damage_cases(base: pathlib.Path) -> list[tuple[str, str]]:
    """Make four damaged copies below base; return (folder name, file named by the error)."""
    cases = []
    for name in ("changed", "missing", "extra", "linked"):
        dest = base / name
        shutil.copytree(DEFAULT, dest)
        target = dest / "src" / "measured.rs"
        if name == "changed":
            target.write_bytes(target.read_bytes() + b" ")
        elif name == "missing":
            target.unlink()
        elif name == "extra":
            (dest / "src" / "extra.rs").write_bytes(b"")
            target = dest / "src" / "extra.rs"
        else:
            target = dest / "src" / "linked.rs"
            target.symlink_to("measured.rs")
        cases.append((name, f"src/{target.name}"))
    return cases


def self_test() -> bool:
    """Check copies below target/: a clean copy passes, each damage fails and names the file."""
    base = pathlib.Path("target") / "core-snapshot-self-test"
    shutil.rmtree(base, ignore_errors=True)
    base.mkdir(parents=True)
    ok = True
    shutil.copytree(DEFAULT, base / "clean")
    if check(base / "clean"):
        print("self-test clean: the copy must pass")
        ok = False
    for name, needle in damage_cases(base):
        errs = check(base / name)
        if not any(needle in e for e in errs):
            print(f"self-test {name}: expected an error naming {needle}, got {errs}")
            ok = False
    shutil.rmtree(base)
    return ok


def main(argv: list[str]) -> int:
    """Run the check or the self-test."""
    if argv[1:] == ["--self-test"]:
        if self_test():
            print("check_core_snapshot self-test: ok")
            return 0
        return 1
    folder = pathlib.Path(argv[1]) if len(argv) > 1 else DEFAULT
    errs = check(folder)
    for e in errs:
        print(f"check_core_snapshot: {e}")
    if not errs:
        print(f"check_core_snapshot: {folder} matches SNAPSHOT")
    return 1 if errs else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
