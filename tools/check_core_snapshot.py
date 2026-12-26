#!/usr/bin/env python3
"""Check a vendor folder against its SNAPSHOT file (standard library only).

Usage: check_core_snapshot.py [folder]   (default: vendor/generated/num-core)
       check_core_snapshot.py --self-test

Each `file <sha256> <path>` line of SNAPSHOT is checked. A missing, extra, changed or linked file
is an error that names the file.
"""
import hashlib
import os
import shutil
import sys

DEFAULT = "vendor/generated/num-core"


def check(folder):
    """Return a list of error texts for the folder."""
    errors = []
    snap = os.path.join(folder, "SNAPSHOT")
    if not os.path.isfile(snap) or os.path.islink(snap):
        return [f"{snap}: SNAPSHOT is missing"]
    expected = {}
    with open(snap, encoding="utf-8") as fh:
        for line in fh:
            parts = line.rstrip("\n").split(" ")
            if parts[0] == "file" and len(parts) >= 3:
                expected[" ".join(parts[2:])] = parts[1]
    found = set()
    for root, dirs, files in os.walk(folder, followlinks=False):
        for name in dirs + files:
            full = os.path.join(root, name)
            if os.path.islink(full):
                errors.append(f"{os.path.relpath(full, folder)}: linked file")
        for name in files:
            full = os.path.join(root, name)
            rel = os.path.relpath(full, folder).replace(os.sep, "/")
            if rel != "SNAPSHOT" and not os.path.islink(full):
                found.add(rel)
    for rel, digest in sorted(expected.items()):
        full = os.path.join(folder, rel)
        if rel not in found:
            errors.append(f"{rel}: missing")
            continue
        with open(full, "rb") as fh:
            actual = hashlib.sha256(fh.read()).hexdigest()
        if actual != digest:
            errors.append(f"{rel}: changed")
    for rel in sorted(found - set(expected)):
        errors.append(f"{rel}: extra file")
    return errors


def self_test():
    """Check copies below target/: a clean copy passes, each damage fails and names the file."""
    base = os.path.join("target", "core-snapshot-self-test")
    if os.path.isdir(base):
        shutil.rmtree(base)
    os.makedirs(base)
    ok = True

    def fresh(name):
        dest = os.path.join(base, name)
        shutil.copytree(DEFAULT, dest)
        return dest

    def expect(name, damage, needle):
        nonlocal ok
        dest = fresh(name)
        damage(dest)
        errs = check(dest)
        if not any(needle in e for e in errs):
            print(f"self-test {name}: expected an error naming {needle}, got {errs}")
            ok = False

    if check(fresh("clean")):
        print("self-test clean: the copy must pass")
        ok = False

    def change(d):
        with open(os.path.join(d, "src", "measured.rs"), "ab") as fh:
            fh.write(b" ")

    def remove(d):
        os.remove(os.path.join(d, "src", "measured.rs"))

    def extra(d):
        with open(os.path.join(d, "src", "extra.rs"), "wb") as fh:
            fh.write(b"")

    def link(d):
        path = os.path.join(d, "src", "linked.rs")
        os.symlink("measured.rs", path)

    expect("changed", change, "src/measured.rs")
    expect("missing", remove, "src/measured.rs")
    expect("extra", extra, "src/extra.rs")
    expect("linked", link, "src/linked.rs")
    shutil.rmtree(base)
    return ok


def main(argv):
    if argv[1:] == ["--self-test"]:
        if self_test():
            print("check_core_snapshot self-test: ok")
            return 0
        return 1
    folder = argv[1] if len(argv) > 1 else DEFAULT
    errs = check(folder)
    for e in errs:
        print(f"check_core_snapshot: {e}")
    if not errs:
        print(f"check_core_snapshot: {folder} matches SNAPSHOT")
    return 1 if errs else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
