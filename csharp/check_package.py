"""Check a RiceMath.Paraxial .nupkg: metadata fields, version, readme, no dependency, native files.

Usage: check_package.py <file.nupkg> <expected version> [<required entry> ...]
"""

import sys
import xml.etree.ElementTree as ET
import zipfile

BASE_ENTRIES = (
    "README.md",
    "lib/net10.0/RiceMath.Paraxial.dll",
    "lib/net10.0/RiceMath.Paraxial.xml",
)


def _text(meta: ET.Element, ns: dict[str, str], tag: str) -> str:
    node = meta.find(f"n:{tag}", ns)
    return (node.text or "").strip() if node is not None else ""


def _check_fields(meta: ET.Element, ns: dict[str, str], version: str) -> list[str]:
    errors: list[str] = []
    want = {
        "id": "RiceMath.Paraxial",
        "version": version,
        "projectUrl": "https://ricemath.com",
        "readme": "README.md",
    }
    for tag, value in want.items():
        if _text(meta, ns, tag).rstrip("/") != value:
            errors.append(f"{tag} is {_text(meta, ns, tag)!r}, expected {value!r}")
    lic = meta.find("n:license", ns)
    if lic is None or (lic.text or "").strip() != "MIT OR Apache-2.0":
        errors.append("license expression is not MIT OR Apache-2.0")
    repo = meta.find("n:repository", ns)
    if repo is None or not (repo.get("url") or "").startswith("https://github.com/"):
        errors.append("repository url is missing")
    if not _text(meta, ns, "description"):
        errors.append("description is missing")
    errors.extend(
        "the package has a package dependency"
        for group in meta.findall("n:dependencies/n:group", ns)
        if group.findall("n:dependency", ns)
    )
    return errors


def _read(path: str) -> tuple[list[str], ET.Element] | None:
    with zipfile.ZipFile(path) as package:
        names = package.namelist()
        nuspecs = [n for n in names if n.endswith(".nuspec")]
        if len(nuspecs) != 1:
            print(f"expected one nuspec, found {nuspecs}")
            return None
        parser = ET.XMLPullParser()
        parser.feed(package.read(nuspecs[0]))
        parser.close()
        # The last "end" event is the root element.
        root = None
        for event in parser.read_events():
            if len(event) == 2 and isinstance(event[1], ET.Element):  # noqa: PLR2004
                root = event[1]
        if root is None:
            print("nuspec has no root element")
            return None
        return names, root


def main(argv: list[str]) -> int:
    """Check the package named in argv and return the exit status."""
    path, version, required = argv[1], argv[2], argv[3:]
    read = _read(path)
    if read is None:
        return 1
    names, root = read
    ns = {"n": root.tag.partition("}")[0].lstrip("{")}
    meta = root.find("n:metadata", ns)
    if meta is None:
        print("no metadata element")
        return 1
    errors = _check_fields(meta, ns, version)
    errors += [f"missing entry {e}" for e in (*BASE_ENTRIES, *required) if e not in names]
    for error in errors:
        print(error)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
