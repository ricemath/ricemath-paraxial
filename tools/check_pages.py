"""Check the user pages of the repository against docs/pages/functions.md.

Run `python3 -I tools/check_pages.py` (the gate does) or `--self-test`.
The Languages line and the footer below are the one source for every page.
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MARKER = "<!-- user-page -->"
BASE = "https://github.com/ricemath/ricemath-paraxial/blob/main/"
LANGUAGES = "**Languages:** " + " | ".join(
    f"[{name}]({url})"
    for name, url in [
        ("Rust", BASE + "README.md"),
        ("Go", BASE + "go/README.md"),
        ("Python", BASE + "python/README.md"),
        ("JavaScript and TypeScript", BASE + "wasm/js/README.md"),
        ("C", BASE + "docs/c-api.md"),
        ("R", BASE + "r/README.md"),
        ("Perl", BASE + "docs/perl.md"),
        ("Java", BASE + "java/README.md"),
        ("Ada", BASE + "docs/ada.md"),
        ("Kotlin", BASE + "kotlin/README.md"),
        ("Fortran", BASE + "fortran/README.md"),
        ("MATLAB and Octave", BASE + "docs/matlab.md"),
        ("C# and .NET", BASE + "csharp/README.md"),
        ("Excel", BASE + "docs/excel-xll.md"),
        ("PHP", BASE + "php/README.md"),
        ("Swift", BASE + "swift/README.md"),
        ("Visual Basic", BASE + "vb/README.md"),
        ("COBOL", BASE + "cobol/README.md"),
    ]
)
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the "
    "[MIT licence](" + BASE + "LICENSE-MIT) or the "
    "[Apache Licence 2.0](" + BASE + "LICENSE-APACHE), at your option.\n\n"
)
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
          "route O", "route X", "not yet published", "names no overlap"]
SPECIAL = ("functions.md", "under-construction.md")
PREP = "<!-- package: in preparation -->"
PREP_PAGES = ["kotlin/README.md", "php/README.md", "swift/README.md", "vb/README.md"]
PLAIN = "**In plain words:**"
# Pages that name every function but have no user-page marker, footer or release notes.
FUNCTION_PAGES: list[str] = []


def norm(name: str) -> str:
    """Compare names without case and without `_`; allow a New prefix (Go)."""
    n = re.sub(r"[^a-z0-9]", "", name.lower())
    return n[3:] if n.startswith("new") and len(n) > 3 else n


def squash(text: str) -> str:
    """Give the text with one space between words."""
    return " ".join(text.split())


def paragraph_after(lines: list[str], start: int) -> str:
    """Give the In plain words paragraph that follows the header at `start`."""
    for j in range(start + 1, len(lines)):
        if re.match(r"#{1,6}\s", lines[j]):
            break
        if lines[j].startswith(PLAIN):
            block = [lines[j][len(PLAIN) :]]
            for line in lines[j + 1 :]:
                if not line.strip():
                    break
                block.append(line)
            return squash(" ".join(block))
    return ""


def sections(text: str) -> dict[str, str]:
    """Map the normalised header name to its squashed In plain words paragraph."""
    found: dict[str, str] = {}
    lines = text.split("\n")
    for i, line in enumerate(lines):
        m = re.match(r"#{2,6}\s+(.*)$", line)
        if m:
            found.setdefault(norm(m.group(1)), paragraph_after(lines, i))
    return found


def public_functions() -> list[str]:
    """Give the name of each public function of the crate."""
    names: list[str] = []
    for path in sorted((ROOT / "src").glob("*.rs")):
        names += re.findall(r"^pub fn (\w+)", path.read_text(encoding="utf-8"), re.MULTILINE)
    return names


def omitted(text: str) -> set[str]:
    """Give the normalised names that a Not in this language line names."""
    names: set[str] = set()
    for line in re.findall(r"^Not in this language:(.*)$", text, re.MULTILINE):
        names |= {norm(n) for n in re.split(r"[,\s]+", line.replace("`", "")) if n}
    return names


def check_functions(label: str, text: str, funcs: list[str], reference: str) -> list[str]:
    """Give the faults of the function sections of one page."""
    faults: list[str] = []
    own, ref, skipped = sections(text), sections(reference), omitted(text)
    # The reference may declare an API that only the Rust library exposes.
    if label not in {"README.md", "docs/pages/functions.md"}:
        for block in re.split(r"(?m)^#{2,6} ", reference)[1:]:
            if "**Availability:** Rust only." in block:
                skipped.add(norm(block.split("\n", 1)[0]))
    for name in funcs:
        key = norm(name)
        if key not in own:
            if key not in skipped:
                faults.append(f"{label}: no section for function {name}")
        elif not own[key]:
            faults.append(f"{label}: no 'In plain words' paragraph for {name}")
        elif own[key] != ref.get(key):
            faults.append(f"{label}: the plain words of {name} differ from functions.md")
    return faults


def check_page(label: str, text: str, funcs: list[str], reference: str) -> list[str]:
    """Give the faults of one page. `reference` is the text of functions.md."""
    if MARKER not in text:
        return []
    faults: list[str] = []
    base = label.rsplit("/", 1)[-1]
    languages = LANGUAGES
    if label == "docs/excel.md":
        languages = languages.replace("docs/excel-xll.md", "docs/excel.md")
    if languages not in text:
        faults.append(f"{label}: the Languages line is missing or changed")
    if FOOTER not in text:
        faults.append(f"{label}: the footer text is missing or changed")
    if base not in SPECIAL and "## Release notes" not in text:
        faults.append(f"{label}: the section '## Release notes' is missing")
    body = text.rsplit("\n## Technical notes", 1)[0]
    faults += [f"{label}: banned text '{w}'" for w in BANNED if w in body]
    if base == "under-construction.md":
        return faults
    if PREP in text and label in PREP_PAGES:
        return faults
    return faults + check_functions(label, text, funcs, reference)


def check_function_page(label: str, text: str, funcs: list[str], reference: str) -> list[str]:
    """Give the function faults of a page that is not a full user page (no marker, no footer)."""
    return check_functions(label, text, funcs, reference)


def check_guide(rel: str) -> list[str]:
    """Check the guide page of uncertainty: banned text, section order, links to it."""
    faults: list[str] = []
    path = ROOT / rel
    if not path.is_file():
        return [f"{rel}: the page is missing"]
    text = path.read_text(encoding="utf-8")
    faults += [f"{rel}: banned text '{w}'" for w in BANNED if w in text]
    heads = [ln for ln in text.split("\n") if ln.startswith("## ")]
    if len(heads) < 2 or heads[1] != "## Without uncertainty nothing changes":
        faults.append(f"{rel}: the second section must be 'Without uncertainty nothing changes'")
    name = rel.rsplit("/", 1)[-1]
    for other in ("docs/guide/index.md", "docs/pages/functions.md"):
        if name not in (ROOT / other).read_text(encoding="utf-8"):
            faults.append(f"{other}: no link to {name}")
    return faults


REGISTRY_ABSENCE = re.compile(
    r"\b(?:not on|not yet on|not in)\b[^.\n]*\b(?:NuGet|Maven Central|npm|CPAN|PyPI|crates\.io)\b",
    re.IGNORECASE,
)


def check_registry_absence(label: str, text: str) -> list[str]:
    """Fail when a user page says a package is not on/in a registry."""
    if label == "docs/release-checklist-0.1.md":
        return []
    if REGISTRY_ABSENCE.search(text):
        return [f"{label}: says package is not on/in a registry"]
    return []


def run() -> int:
    """Check functions.md and every user page. Give 1 if a fault is found."""
    funcs = public_functions()
    reference = (ROOT / "docs/pages/functions.md").read_text(encoding="utf-8")
    paths = ["kotlin/README.md", "php/README.md", "swift/README.md", "vb/README.md",
             "README.md", "python/README.md", "wasm/js/README.md", "go/README.md", "r/README.md",
             "java/README.md", "csharp/README.md", "cobol/README.md", "fortran/README.md"]
    for pattern in ("docs/*.md", "docs/pages/*.md"):
        paths += sorted(str(p.relative_to(ROOT)) for p in ROOT.glob(pattern))
    faults: list[str] = []
    for rel in FUNCTION_PAGES:
        text = (ROOT / rel).read_text(encoding="utf-8")
        faults += check_function_page(rel, text, funcs, reference)
    for rel in paths:
        if (ROOT / rel).is_file():
            text = (ROOT / rel).read_text(encoding="utf-8")
            faults += check_page(rel, text, funcs, reference)
            faults += check_registry_absence(rel, text)
    faults += check_guide("docs/guide/numbers-with-an-uncertainty.md")
    for fault in faults:
        print(f"check_pages: {fault}", file=sys.stderr)
    return 1 if faults else 0


def self_test() -> int:
    """Check that each fault is found. Give 0 when all cases work."""
    ref = "### rafter_length\n\n" + PLAIN + " Tells you how long.\n\n**Inputs:** x\n"
    good = (
        "# T\n\n" + LANGUAGES + "\n\n## RafterLength\n\n" + PLAIN + " Tells you how long.\n\n"
        "## Release notes\n\nNew.\n\n" + FOOTER + MARKER + "\n"
    )
    funcs = ["rafter_length"]
    excel = good.replace("docs/excel-xll.md", "docs/excel.md")
    assert check_page("docs/excel.md", excel, funcs, ref) == [], "Excel links to its own page"
    assert check_page("docs/excel.md", good, funcs, ref), "the XLL link does not identify Office.js"
    assert check_page("p.md", good, funcs, ref) == [], "a good page must pass"
    assert check_page("p.md", "no marker here", funcs, ref) == [], "no marker, no check"
    cases = {
        "missing section": good.replace("## RafterLength", "## Other"),
        "changed plain words": good.replace("how long", "how short"),
        "missing footer": good.replace(FOOTER, ""),
        "banned text": good.replace("New.", "See PLAN.md."),
        "missing languages": good.replace(LANGUAGES, ""),
        "missing release notes": good.replace("## Release notes", "## News"),
    }
    for case, page in cases.items():
        found = check_page("p.md", page, funcs, ref)
        assert found, case
        assert all(f.startswith("p.md:") for f in found), case
    prep = good.replace("## RafterLength", PREP + "\n\n## Other")
    assert not check_page("php/README.md", prep, funcs, ref), "in preparation"
    assert check_page("php/README.md", prep.replace(PREP, ""), funcs, ref), "no line, all checks"
    tech = good.replace("New.", "x\n\n## Technical notes\n\nPLAN.md")
    assert check_page("p.md", tech, funcs, ref) == [], "banned text is allowed in notes"
    skip = good.replace("## RafterLength", "Not in this language: rafterLength\n\n## Other")
    assert check_page("p.md", skip, funcs, ref) == [], "a named omission is allowed"
    go_page = good.replace("## RafterLength", "## NewRafterLength")
    assert check_page("p.md", go_page, funcs, ref) == [], "a New prefix is allowed"
    rust_ref = ref + "\n**Availability:** Rust only.\n"
    assert not check_page("binding.md", skip.replace("Not in this language: rafterLength", ""),
                          funcs, rust_ref), "Rust-only APIs may be absent from bindings"
    assert check_page("README.md", skip.replace("Not in this language: rafterLength", ""),
                      funcs, rust_ref), "Rust-only APIs must be on the Rust page"
    assert not check_function_page("f.md", "## RafterLength\n\n" + PLAIN + " Tells you how long.\n",
                                   funcs, ref), "a function page needs no footer"
    assert check_function_page("f.md", "# T\n", funcs, ref), (
        "a function page must name each function"
    )
    assert not check_function_page("f.md", "Not in this language: rafter_length\n", funcs, ref)
    assert "fortran/README.md" not in FUNCTION_PAGES, "the Fortran page is a full user page"
    bad_reg = check_registry_absence("p.md", "The package is not on NuGet yet.")
    assert bad_reg, "registry absence must fail"
    assert "p.md" in bad_reg[0], "registry absence must name the page"
    assert not check_registry_absence(
        "p.md", "If the registry does not have this version, build it from the source:"
    )
    print("check_pages: self-test passed")
    return 0


if __name__ == "__main__":
    sys.exit(self_test() if "--self-test" in sys.argv[1:] else run())
