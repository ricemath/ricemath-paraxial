"""Check a RiceMath.Paraxial .nupkg: metadata fields, version, readme, no dependency, native files.

Usage: check_package.py <file.nupkg> <expected version> [<required entry> ...]
"""

import sys
import zipfile
import xml.etree.ElementTree as ET


def main(argv: list[str]) -> int:
    path, version, required = argv[1], argv[2], argv[3:]
    errors: list[str] = []
    with zipfile.ZipFile(path) as package:
        names = package.namelist()
        nuspecs = [n for n in names if n.endswith(".nuspec")]
        if len(nuspecs) != 1:
            print(f"expected one nuspec, found {nuspecs}")
            return 1
        root = ET.fromstring(package.read(nuspecs[0]))
    ns = {"n": root.tag.partition("}")[0].lstrip("{")}
    meta = root.find("n:metadata", ns)
    assert meta is not None

    def text(tag: str) -> str:
        node = meta.find(f"n:{tag}", ns)
        return (node.text or "").strip() if node is not None else ""

    want = {"id": "RiceMath.Paraxial", "version": version, "projectUrl": "https://ricemath.com", "readme": "README.md"}
    for tag, value in want.items():
        if text(tag).rstrip("/") != value:
            errors.append(f"{tag} is {text(tag)!r}, expected {value!r}")
    lic = meta.find("n:license", ns)
    if lic is None or (lic.text or "").strip() != "MIT OR Apache-2.0":
        errors.append("license expression is not MIT OR Apache-2.0")
    repo = meta.find("n:repository", ns)
    if repo is None or not (repo.get("url") or "").startswith("https://github.com/"):
        errors.append("repository url is missing")
    if not text("description"):
        errors.append("description is missing")
    for group in meta.findall("n:dependencies/n:group", ns):
        if group.findall("n:dependency", ns):
            errors.append("the package has a package dependency")
    for entry in ["README.md", "lib/net10.0/RiceMath.Paraxial.dll", "lib/net10.0/RiceMath.Paraxial.xml", *required]:
        if entry not in names:
            errors.append(f"missing entry {entry}")
    for error in errors:
        print(error)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
