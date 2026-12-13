#!/usr/bin/env python3
"""Check the user pages of the repository against docs/pages/functions.md.

Run `python3 -I tools/check_pages.py` (the gate does) or `--self-test`.
The Languages line and the footer below are the one source for every page.
"""
import glob
import os
import re
import sys

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
MARKER = "<!-- user-page -->"
BASE = "https://github.com/ricemath/ricemath-paraxial/blob/main/"
UC = BASE + "docs/pages/under-construction.md#"
LANGUAGES = "**Languages:** " + " | ".join(
    "[%s](%s)" % (name, url)
    for name, url in [
        ("Rust", BASE + "README.md"),
        ("Go", BASE + "go/README.md"),
        ("Python", BASE + "python/README.md"),
        ("JavaScript and TypeScript", BASE + "wasm/js/README.md"),
        ("C", BASE + "docs/c-api.md"),
        ("R (under construction)", UC + "r"),
        ("Perl", BASE + "docs/perl.md"),
        ("Java (under construction)", UC + "java"),
        ("Ada (under construction)", UC + "ada"),
        ("Kotlin (under construction)", UC + "kotlin"),
        ("Fortran (under construction)", UC + "fortran"),
        ("MATLAB and Octave", BASE + "docs/matlab.md"),
        ("C# and .NET (under construction)", UC + "csharp"),
        ("Excel", BASE + "docs/excel-xll.md"),
        ("PHP (under construction)", UC + "php"),
        ("Swift (under construction)", UC + "swift"),
        ("Visual Basic (under construction)", UC + "vb"),
    ]
)
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](" + BASE + "LICENSE-MIT) "
    "or the [Apache Licence 2.0](" + BASE + "LICENSE-APACHE), at your option.\n\n"
)
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
          "route O", "route X", "not yet published", "names no overlap"]
SPECIAL = ("functions.md", "under-construction.md")
PLAIN = "**In plain words:**"


def norm(name):
    """Compare names without case and without `_`; allow a New prefix (Go)."""
    n = re.sub(r"[^a-z0-9]", "", name.lower())
    return n[3:] if n.startswith("new") and len(n) > 3 else n


def squash(text):
    return " ".join(text.split())


def sections(text):
    """Map normalised header name -> squashed In plain words paragraph ('' if none)."""
    found, lines = {}, text.split("\n")
    for i, line in enumerate(lines):
        m = re.match(r"#{2,6}\s+(.*)$", line)
        if not m:
            continue
        para = ""
        for j in range(i + 1, len(lines)):
            if re.match(r"#{1,6}\s", lines[j]):
                break
            if lines[j].startswith(PLAIN):
                block = [lines[j][len(PLAIN):]]
                for k in range(j + 1, len(lines)):
                    if not lines[k].strip():
                        break
                    block.append(lines[k])
                para = squash(" ".join(block))
                break
        found.setdefault(norm(m.group(1)), para)
    return found


def public_functions():
    names = []
    for path in sorted(glob.glob(os.path.join(ROOT, "src", "*.rs"))):
        with open(path, encoding="utf-8") as handle:
            names += re.findall(r"^pub fn (\w+)", handle.read(), re.M)
    return names


def check_page(label, text, funcs, reference):
    """Return the faults of one page. `funcs` are Rust names; `reference` is functions.md."""
    if MARKER not in text:
        return []
    faults, base = [], os.path.basename(label)
    if LANGUAGES not in text:
        faults.append("%s: the Languages line is missing or changed" % label)
    if FOOTER not in text:
        faults.append("%s: the footer text is missing or changed" % label)
    if base not in SPECIAL and "## Release notes" not in text:
        faults.append("%s: the section '## Release notes' is missing" % label)
    body = text.rsplit("\n## Technical notes", 1)[0] if "\n## Technical notes" in text else text
    for word in BANNED:
        if word in body:
            faults.append("%s: banned text '%s'" % (label, word))
    if base == "under-construction.md":
        return faults
    own, ref = sections(text), sections(reference)
    skipped = set()
    for line in re.findall(r"^Not in this language:(.*)$", text, re.M):
        skipped |= {norm(n) for n in re.split(r"[,\s]+", line.replace("`", "")) if n}
    for name in funcs:
        key = norm(name)
        if key in own:
            if not own[key]:
                faults.append("%s: no 'In plain words' paragraph for %s" % (label, name))
            elif own[key] != ref.get(key):
                faults.append("%s: the plain words of %s differ from functions.md" % (label, name))
        elif key not in skipped:
            faults.append("%s: no section for function %s" % (label, name))
    return faults


def run():
    funcs = public_functions()
    with open(os.path.join(ROOT, "docs/pages/functions.md"), encoding="utf-8") as handle:
        reference = handle.read()
    sections_ref = sections(reference)
    faults = ["functions.md: no section for function %s" % f for f in funcs
              if norm(f) not in sections_ref]
    paths = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md"]
    paths += [os.path.relpath(p, ROOT) for p in
              sorted(glob.glob(os.path.join(ROOT, "docs", "*.md"))
                     + glob.glob(os.path.join(ROOT, "docs", "pages", "*.md")))]
    for rel in paths:
        full = os.path.join(ROOT, rel)
        if os.path.isfile(full):
            with open(full, encoding="utf-8") as handle:
                faults += check_page(rel, handle.read(), funcs, reference)
    for fault in faults:
        print("check_pages: " + fault, file=sys.stderr)
    return 1 if faults else 0


def self_test():
    ref = "### rafter_length\n\n" + PLAIN + " Tells you how long.\n\n**Inputs:** x\n"
    good = ("# T\n\n" + LANGUAGES + "\n\n## RafterLength\n\n" + PLAIN + " Tells you how long.\n\n"
            "## Release notes\n\nNew.\n\n" + FOOTER + MARKER + "\n")
    funcs = ["rafter_length"]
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
        assert found and all(f.startswith("p.md:") for f in found), case
    assert check_page("p.md", good.replace("New.", "x\n\n## Technical notes\n\nPLAN.md"), funcs, ref) == []
    skip = good.replace("## RafterLength", "Not in this language: rafterLength\n\n## Other")
    assert check_page("p.md", skip, funcs, ref) == [], "a named omission is allowed"
    assert check_page("p.md", good.replace("## RafterLength", "## NewRafterLength"), funcs, ref) == []
    print("check_pages: self-test passed")
    return 0


if __name__ == "__main__":
    sys.exit(self_test() if "--self-test" in sys.argv[1:] else run())
