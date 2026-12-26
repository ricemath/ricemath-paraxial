#!/usr/bin/env python3
"""Check the vendored copy of ricemath-core against its SNAPSHOT file (standard library only).

Usage: check_core_snapshot.py [folder]   (default: vendor/generated/num-core)
       check_core_snapshot.py --self-test
Each `file <sha256> <path>` line of SNAPSHOT must match one regular file of the folder. A missing,
extra, changed or linked file fails, and the message names the file.
"""
import hashlib
import os
import shutil
import sys

DEFAULT = "vendor/generated/num-core"


def check(folder):
    problems = []
    snap = os.path.join(folder, "SNAPSHOT")
    if not os.path.isfile(snap) or os.path.islink(snap):
        return [f"{snap}: missing"]
    expected = {}
    with open(snap, encoding="utf-8") as fh:
        for line in fh:
            parts = line.rstrip("\n").split(" ", 2)
            if parts[0] == "file" and len(parts) == 3:
                sha, rel = parts[1], parts[2]
                if rel in expected:
                    problems.append(f"{rel}: listed twice")
                expected[rel] = sha
    found = set()
    for root, dirs, files in os.walk(folder, followlinks=False):
        for name in dirs + files:
            path = os.path.join(root, name)
            if os.path.islink(path):
                problems.append(f"{os.path.relpath(path, folder)}: is a link")
        for name in files:
            path = os.path.join(root, name)
            rel = os.path.relpath(path, folder)
            if rel != "SNAPSHOT" and not os.path.islink(path):
                found.add(rel)
    for rel in sorted(expected):
        path = os.path.join(folder, rel)
        if rel not in found:
            if not os.path.islink(path):
                problems.append(f"{rel}: missing")
            continue
        with open(path, "rb") as fh:
            if hashlib.sha256(fh.read()).hexdigest() != expected[rel]:
                problems.append(f"{rel}: changed")
    for rel in sorted(found - set(expected)):
        problems.append(f"{rel}: extra file")
    return problems


def self_test():
    base = "target/check_core_snapshot_selftest"
    if os.path.isdir(base):
        shutil.rmtree(base)
    os.makedirs(base)
    ok = True
    try:
        def fresh(name):
            dest = os.path.join(base, name)
            shutil.copytree(DEFAULT, dest, symlinks=True)
            return dest

        if check(fresh("clean")):
            print("self-test: a clean copy fails")
            ok = False
        cases = {
            "changed": lambda d: open(os.path.join(d, "src/measured.rs"), "ab").write(b"x"),
            "missing": lambda d: os.remove(os.path.join(d, "src/measured.rs")),
            "extra": lambda d: open(os.path.join(d, "src/extra.rs"), "w").write(""),
            "linked": lambda d: (
                os.remove(os.path.join(d, "src/measured.rs")),
                os.symlink("float.rs", os.path.join(d, "src/measured.rs")),
            ),
        }
        for name, mutate in cases.items():
            d = fresh(name)
            mutate(d)
            problems = check(d)
            if not any("measured.rs" in p or "extra.rs" in p for p in problems):
                print(f"self-test: case {name} not found: {problems}")
                ok = False
    finally:
        shutil.rmtree(base, ignore_errors=True)
    return ok


def main(argv):
    if argv[1:] == ["--self-test"]:
        return 0 if self_test() else 1
    folder = argv[1] if len(argv) > 1 else DEFAULT
    problems = check(folder)
    for p in problems:
        print(f"check_core_snapshot: {p}")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
