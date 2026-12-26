"""Check the vendored copy of ricemath-core against its SNAPSHOT file (standard library only).

Usage: check_core_snapshot.py [folder]   (default: vendor/generated/num-core)
       check_core_snapshot.py --self-test
Each `file <sha256> <path>` line of SNAPSHOT must match one regular file of the folder. A missing,
extra, changed or linked file fails, and the message names the file.
"""

import hashlib
import shutil
import sys
from collections.abc import Callable
from pathlib import Path

DEFAULT = "vendor/generated/num-core"


def read_snapshot(snap: Path, problems: list[str]) -> dict[str, str]:
    """Read the `file <sha256> <path>` lines of SNAPSHOT."""
    expected = {}
    for line in snap.read_text(encoding="utf-8").splitlines():
        parts = line.split(" ", 2)
        if parts[0] == "file" and len(parts) == 3:
            if parts[2] in expected:
                problems.append(f"{parts[2]}: listed twice")
            expected[parts[2]] = parts[1]
    return expected


def scan(folder: Path, problems: list[str]) -> set[str]:
    """Give the regular files of the folder; note each link."""
    found = set()
    for path in sorted(folder.rglob("*")):
        rel = path.relative_to(folder).as_posix()
        if path.is_symlink():
            problems.append(f"{rel}: is a link")
        elif path.is_file() and rel != "SNAPSHOT":
            found.add(rel)
    return found


def check(folder: str | Path) -> list[str]:
    """Give the list of problems of a folder against its SNAPSHOT."""
    folder = Path(folder)
    snap = folder / "SNAPSHOT"
    if not snap.is_file() or snap.is_symlink():
        return [f"{snap}: missing"]
    problems = []
    expected = read_snapshot(snap, problems)
    found = scan(folder, problems)
    for rel in sorted(expected):
        path = folder / rel
        if rel in found:
            if hashlib.sha256(path.read_bytes()).hexdigest() != expected[rel]:
                problems.append(f"{rel}: changed")
        elif not path.is_symlink():
            problems.append(f"{rel}: missing")
    problems.extend(f"{rel}: extra file" for rel in sorted(found - set(expected)))
    return problems


def mutate_linked(d: Path) -> None:
    """Change measured.rs of a copy into a link."""
    target = d / "src/measured.rs"
    target.unlink()
    target.symlink_to("float.rs")


def mutate_changed(d: Path) -> None:
    """Change one byte of measured.rs of a copy."""
    with (d / "src/measured.rs").open("ab") as fh:
        fh.write(b"x")


def mutate_missing(d: Path) -> None:
    """Delete measured.rs of a copy."""
    (d / "src/measured.rs").unlink()


def mutate_extra(d: Path) -> None:
    """Add a file that SNAPSHOT does not list."""
    (d / "src/extra.rs").write_text("")


MUTATIONS: dict[str, Callable[[Path], None]] = {
    "changed": mutate_changed,
    "missing": mutate_missing,
    "extra": mutate_extra,
    "linked": mutate_linked,
}


def self_test() -> bool:
    """Check that each kind of change to a copy is found."""
    base = Path("target/check_core_snapshot_selftest")
    shutil.rmtree(base, ignore_errors=True)
    base.mkdir(parents=True)
    ok = True
    try:
        clean = base / "clean"
        shutil.copytree(DEFAULT, clean, symlinks=True)
        if check(clean):
            print("self-test: a clean copy fails")
            ok = False
        for name, mutate in MUTATIONS.items():
            d = base / name
            shutil.copytree(DEFAULT, d, symlinks=True)
            mutate(d)
            problems = check(d)
            if not any("measured.rs" in p or "extra.rs" in p for p in problems):
                print(f"self-test: case {name} not found: {problems}")
                ok = False
    finally:
        shutil.rmtree(base, ignore_errors=True)
    return ok


def main(argv: list[str]) -> int:
    """Run the check or the self-test."""
    if argv[1:] == ["--self-test"]:
        return 0 if self_test() else 1
    problems = check(argv[1] if len(argv) > 1 else DEFAULT)
    for p in problems:
        print(f"check_core_snapshot: {p}")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
