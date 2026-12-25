"""Check and write the source register of the public functions.

Run `python3 -I tools/bibliography.py --check` (the gate does) or `--write`.
Use `--root DIR` to work on another tree (the tests do). Form of the files:
docs/bibliography/README.md. Standard library only.
"""

import re
import sys
import textwrap
import tomllib
from pathlib import Path
from typing import Any

KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
WORK_KINDS = {"paper", "book", "standard", "report", "dataset", "web", "code"}
READS = {"direct", "via", "none"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
README_MARK = "<!-- bibliography-counts -->"
BASE = "https://github.com/ricemath/ricemath-paraxial/blob/main/"
FN = re.compile(r"^(\s*)pub\s+(?:const\s+)?(?:unsafe\s+)?fn\s+(\w+)")
IMPL = re.compile(r"^impl(?:<[^>]*>)?\s+(\w+)")
HEAD = re.compile(r"#{2,6}\s+(.*)$")
GAP_HINT = "docs/missing-citations.txt"
Data = dict[str, Any]


def scan_src(root: Path) -> dict[str, tuple[Path, int, str]]:
    """Give {name: (file, line index, module)} for each public function."""
    found = {}
    for path in sorted((root / "src").glob("*.rs")):
        kind = None
        lines = path.read_text(encoding="utf-8").split("\n")
        for i, line in enumerate(lines):
            if line.startswith("#[cfg(test)]"):
                break
            impl = IMPL.match(line)
            if impl:
                kind = None if " for " in line else impl.group(1)
            elif line.startswith("}"):
                kind = None
            fn = FN.match(line)
            if fn and (len(fn.group(1)) == 0 or (kind and len(fn.group(1)) == 4)):
                name = f"{kind}::{fn.group(2)}" if fn.group(1) else fn.group(2)
                found[name] = (path, i, path.stem)
    return found


def slug(heading: str) -> str:
    """Give the anchor of a heading."""
    text = heading.strip().lower().replace("`", "")
    return re.sub(r"[^a-z0-9_ -]", "", text).replace(" ", "-")


def headings(path: Path) -> dict[str, str]:
    """Give {slug: section text} of a method file."""
    out: dict[str, str] = {}
    name, body = None, []
    for line in path.read_text(encoding="utf-8").split("\n"):
        found = HEAD.match(line)
        if found:
            if name is not None:
                out[name] = "\n".join(body)
            name, body = slug(found.group(1)), []
        else:
            body.append(line)
    if name is not None:
        out[name] = "\n".join(body)
    return out


def read_lines(path: Path) -> list[str]:
    """Give the non-empty stripped lines of a text file, or none when it is absent."""
    if not path.exists():
        return []
    return [x.strip() for x in path.read_text(encoding="utf-8").split("\n") if x.strip()]


def load(root: Path) -> Data:
    """Read the register files of a tree."""
    b = root / "docs" / "bibliography"
    data: Data = {"works": {}, "funcs": {}, "gaps": {}, "first": set()}
    for key, name in (("works", "works.toml"), ("funcs", "functions.toml")):
        if (b / name).exists():
            data[key] = tomllib.loads((b / name).read_text(encoding="utf-8"))
    for line in read_lines(root / GAP_HINT):
        name, _, reason = line.partition("\t")
        data["gaps"][name.strip()] = reason.strip()
    data["first"] = set(read_lines(b / "first-gaps.txt"))
    return data


def entry_of(funcs: Data, name: str) -> Data | None:
    """Give the entry of a function, or of its type (`Type::*`), or None."""
    if name in funcs:
        return funcs[name]
    if "::" in name:
        return funcs.get(name.partition("::")[0] + "::*")
    return None


def good_ref(ref: Data, works: Data) -> bool:
    """Tell if a ref is a read source with a locator, from a work that counts."""
    work = works.get(str(ref.get("work")), {})
    loc = str(ref.get("locator", "")).strip()
    return (
        ref.get("read") in ("direct", "via")
        and loc not in ("", "missing")
        and work.get("kind") != "web"
    )


def method_section(root: Path, e: Data) -> str | None:
    """Give the text of the method section of an entry, or None."""
    path, _, anchor = str(e.get("method", "")).partition("#")
    if not path or not (root / path).is_file():
        return None
    return headings(root / path).get(anchor)


def is_complete(data: Data, root: Path, name: str, seen: tuple[str, ...] = ()) -> bool:
    """Tell if a function has a complete source entry."""
    e = entry_of(data["funcs"], name)
    if e is None or name in seen:
        return False
    kind = e.get("kind")
    if kind == "same-as":
        return is_complete(data, root, e.get("of", ""), (*seen, name))
    if kind in ("definition", "derived"):
        sec = method_section(root, e)
        word = "**Definition.**" if kind == "definition" else "**Derivation.**"
        return sec is not None and word in sec
    return any(good_ref(r, data["works"]) for r in e.get("refs", []))


def check_listing(root: Path, src: dict, data: Data) -> list[str]:
    """Check the entries against the gap lists and the names in src/."""
    errs = []
    gaps = data["gaps"]
    for name in sorted(src):
        has = entry_of(data["funcs"], name) is not None
        done = is_complete(data, root, name)
        if not has and name not in gaps:
            errs.append(
                f'{name}: no entry; add ["{name}"] to docs/bibliography/functions.toml '
                f"or the name and a reason to {GAP_HINT}"
            )
        if name in gaps and done:
            errs.append(f"{name}: complete, but listed in {GAP_HINT}; remove the line")
        if has and not done and name not in gaps:
            errs.append(f"{name}: not complete; add the line `{name}<TAB>reason` to {GAP_HINT}")
    for name in sorted(gaps):
        if name not in data["first"]:
            errs.append(
                f"{name}: gap name is not in docs/bibliography/first-gaps.txt "
                "(the list only gets shorter)"
            )
        if name not in src:
            errs.append(f"{name}: gap name does not exist in src/")
        if not gaps[name]:
            errs.append(f"{name}: gap line has no reason; write `{name}<TAB>reason`")
    errs += [
        f"{n}: name in first-gaps.txt does not exist in src/"
        for n in sorted(data["first"])
        if n not in src
    ]
    return errs


def check_refs(key: str, e: Data, works: Data) -> list[str]:
    """Check the refs of one entry."""
    errs = []
    for r in e.get("refs", []):
        if r.get("work") not in works:
            errs.append(
                f"{key}: ref names no work: {r.get('work')}; add it to docs/bibliography/works.toml"
            )
        if r.get("read") not in READS:
            errs.append(f"{key}: read must be direct, via or none")
        if r.get("role") not in ROLES:
            errs.append(f"{key}: role must be one of {sorted(ROLES)}")
        if r.get("read") == "via" and r.get("via") not in works:
            errs.append(f"{key}: read via needs `via` = the key of a work that was read")
        if r.get("read") in ("direct", "via") and str(r.get("locator", "")).strip() in (
            "",
            "missing",
        ):
            errs.append(
                f"{key}: a direct or via ref needs a locator that was read; "
                'write read = "none" and locator = "missing" if not'
            )
    return errs


def check_entry(root: Path, src: dict, data: Data, key: str) -> list[str]:
    """Check one entry of functions.toml."""
    e = data["funcs"][key]
    prefix = key[:-1]
    if key not in src and not (key.endswith("::*") and any(n.startswith(prefix) for n in src)):
        return [f"{key}: name does not exist in src/"]
    kind = e.get("kind")
    if kind not in KINDS:
        return [f"{key}: kind must be one of {sorted(KINDS)}"]
    if kind == "same-as":
        errs = [f"{key}: a same-as entry has no refs; remove them"] if e.get("refs") else []
        if e.get("of") not in src:
            errs.append(f"{key}: same-as needs `of` = the name of an existing function")
        return errs
    errs = check_refs(key, e, data["works"])
    if method_section(root, e) is None:
        errs.append(
            f"{key}: method heading is missing; write "
            '`method = "docs/methods/<module>.md#<heading>"` and the section'
        )
    return errs


def check_data(root: Path, src: dict, data: Data) -> list[str]:
    """Give every fault of the register as a text that names the function."""
    errs = check_listing(root, src, data)
    for key in sorted(data["funcs"]):
        errs += check_entry(root, src, data, key)
    for key, w in sorted(data["works"].items()):
        errs += [
            f"{key}: work has no `{need}`"
            for need in ("kind", "authors", "title", "year", "checked")
            if need not in w
        ]
        if w.get("kind") not in WORK_KINDS:
            errs.append(f"{key}: work kind must be one of {sorted(WORK_KINDS)}")
    return errs


def work_text(w: Data) -> str:
    """Give one line of text that names a work."""
    parts = [f"{'; '.join(w.get('authors', []))} ({w.get('year')}). {w.get('title')}."]
    if w.get("container"):
        c = w["container"] + (f" {w['volume']}" if w.get("volume") else "")
        c += f"({w['issue']})" if w.get("issue") else ""
        c += f", {w['pages']}" if w.get("pages") else ""
        parts.append(c + ".")
    if w.get("publisher"):
        parts.append(w["publisher"] + ".")
    if w.get("doi"):
        parts.append("doi:" + w["doi"])
    elif w.get("url"):
        parts.append("<" + w["url"] + ">")
    return " ".join(parts)


def read_words(ref: Data) -> str:
    """Give the read state of a ref in plain words."""
    if ref.get("read") == "direct":
        return "read directly"
    if ref.get("read") == "via":
        return f"read through {ref.get('via')}"
    return "not read"


def bib_text(works: Data) -> str:
    """Give the text of works.bib."""
    kinds = {"paper": "article", "book": "book", "report": "techreport"}
    fields = (
        ("container", "journal"),
        ("volume", "volume"),
        ("issue", "number"),
        ("pages", "pages"),
        ("publisher", "publisher"),
        ("edition", "edition"),
        ("doi", "doi"),
        ("url", "url"),
    )
    out = []
    for key, w in sorted(works.items()):
        out.extend(
            (
                f"@{kinds.get(w.get('kind'), 'misc')}{{{key},",
                "  author = {" + " and ".join(w.get("authors", [])) + "},",
            )
        )
        out.extend(
            (
                "  title = {" + str(w.get("title")) + "},",
                f"  year = {{{w.get('year')}}},",
            )
        )
        out += [f"  {b} = {{{w[f]}}}," for f, b in fields if w.get(f)]
        out += ["}", ""]
    return "\n".join(out)


def page_text(data: Data, src: dict) -> str:
    """Give the text of docs/pages/bibliography.md."""
    uses: dict[str, list] = {k: [] for k in data["works"]}
    for name, e in sorted(data["funcs"].items()):
        for r in e.get("refs", []):
            if r.get("work") in uses:
                uses[r["work"]].append((name, r))
    intro = (
        "Each work below, the functions that use it, and whether anyone read it. "
        "Publication data checked in a register prove the data, not that the work was read."
    )
    out = ["# Bibliography", "", intro, ""]
    for key, w in sorted(data["works"].items()):
        out += [f"## {key}", "", work_text(w), "", f"Data checked: {w.get('checked')}.", ""]
        if not uses[key]:
            out += ["No function uses this work yet.", ""]
        out += [
            f"- `{n}`: {r.get('role')}, locator {r.get('locator')}, {read_words(r)}."
            for n, r in uses[key]
        ]
        out += [""] if uses[key] else []
    out += [
        "## Functions without a complete source",
        "",
        f"{len(data['gaps'])} of {len(src)} public functions are in {GAP_HINT}.",
        "",
    ]
    return "\n".join(out).rstrip("\n") + "\n"


def refs_block(data: Data, name: str) -> list[str] | None:
    """Give the rustdoc lines (no prefix) of the References part, or None."""
    e = entry_of(data["funcs"], name)
    if e is None or name.endswith("::*") or (name not in data["funcs"] and "::" in name):
        return None
    lines = ["# References"]
    if e["kind"] == "same-as":
        lines.append(f"Same method and sources as `{e.get('of')}`.")
    else:
        lines.append(f"Method: `{e.get('method')}` (kind: {e['kind']}).")
    if name in data["gaps"]:
        gap_text = re.sub(r"\b([a-z0-9]+(?:_[a-z0-9]+)+)\b", r"`\1`", data["gaps"][name])
        lines.append(f"Source not complete yet: {gap_text}.")
    for r in e.get("refs", []):
        w = data["works"].get(r.get("work"), {})
        lines.append(f"- {work_text(w)} Locator: {r.get('locator')}; {read_words(r)}.")
    out: list[str] = []
    for text in lines:
        out += textwrap.wrap(
            text,
            92,
            subsequent_indent="  " if text.startswith("- ") else "",
            break_on_hyphens=False,
            break_long_words=False,
        )
    return out


def doc_span(lines: list[str], fn_line: int) -> tuple[int, int]:
    """Give (start, end) of the doc block above the function; end is exclusive."""
    i = fn_line - 1
    while i >= 0 and not lines[i].lstrip().startswith("///"):
        s = lines[i].strip()
        if not s or s.endswith(("}", ";")):
            return fn_line, fn_line
        i -= 1
    if i < 0:
        return fn_line, fn_line
    end = i + 1
    while i >= 0 and lines[i].lstrip().startswith("///"):
        i -= 1
    return i + 1, end


def set_references(doc: list[str], block: list[str] | None, indent: str) -> list[str]:
    """Give a doc block with its References part replaced by `block`."""
    heads = [j for j, t in enumerate(doc) if t.strip() == "/// # References"]
    if heads:
        k = heads[0] + 1
        while k < len(doc) and not re.match(r"\s*/// # ", doc[k]):
            k += 1
        at_end = k == len(doc)
        del doc[heads[0] : k]
        while at_end and doc[-1].strip() == "///":
            doc.pop()
    if block:
        new = [f"{indent}/// {t}" for t in block] + [f"{indent}///"]
        further = [j for j, t in enumerate(doc) if t.strip() == "/// # Further reading"]
        if further:
            doc[further[0] : further[0]] = new
        else:
            doc += [f"{indent}///", *new[:-1]]
    return doc


def rewrite_src(data: Data, src: dict) -> dict[Path, str]:
    """Give {path: new text} of the source files with the References parts set."""
    by_file: dict[Path, list] = {}
    for name, (path, line, _) in src.items():
        by_file.setdefault(path, []).append((line, name))
    out = {}
    for path, items in by_file.items():
        lines = path.read_text(encoding="utf-8").split("\n")
        for line, name in sorted(items, reverse=True):
            start, end = doc_span(lines, line)
            if start == end:
                continue
            indent = lines[start][: len(lines[start]) - len(lines[start].lstrip())]
            lines[start:end] = set_references(lines[start:end], refs_block(data, name), indent)
        out[path] = "\n".join(lines)
    return out


def sources_note(data: Data, name: str) -> str:
    """Give the text of the Sources line of a function page."""
    e = data["funcs"][name]
    if e["kind"] == "same-as":
        note = f"Same method and sources as `{e.get('of')}`."
    else:
        refs = [
            f"{data['works'].get(r['work'], {}).get('title')} ({read_words(r)})"
            for r in e.get("refs", [])
        ]
        note = f"How it works: {e.get('method')}. Sources: " + ("; ".join(refs) or "none named")
        note += "."
    if name in data["gaps"]:
        note += f" Not complete yet: {data['gaps'][name]}."
    return note


def rewrite_functions_page(data: Data, text: str) -> str:
    """Give docs/pages/functions.md with one Sources line in each function section."""
    lines = text.split("\n")
    for name in sorted(data["funcs"]):
        idx = [i for i, t in enumerate(lines) if t == f"### {name}"]
        if "::" in name or not idx:
            continue
        start = idx[0] + 1
        end = start
        while end < len(lines) and not lines[end].startswith("#"):
            end += 1
        body = [t for t in lines[start:end] if not t.startswith("**Sources:**")]
        while body and not body[-1].strip():
            body.pop()
        lines[start:end] = [*body, "", f"**Sources:** {sources_note(data, name)}", ""]
    return "\n".join(lines)


def counts_line(data: Data, src: dict, root: Path) -> str:
    """Give the README line with the true counts."""
    done = sum(1 for n in src if is_complete(data, root, n))
    return (
        f"{README_MARK} Sources: {done} of {len(src)} public functions have a complete "
        f"source entry; see [the bibliography]({BASE}docs/pages/bibliography.md)."
    )


def expected(root: Path, src: dict, data: Data) -> dict[Path, str]:
    """Give {path: text} of every file that --write makes."""
    files = {
        root / "docs/bibliography/works.bib": bib_text(data["works"]),
        root / "docs/pages/bibliography.md": page_text(data, src),
    }
    files.update(rewrite_src(data, src))
    page = root / "docs/pages/functions.md"
    if page.exists():
        files[page] = rewrite_functions_page(data, page.read_text(encoding="utf-8"))
    readme = root / "README.md"
    if readme.exists():
        lines = readme.read_text(encoding="utf-8").split("\n")
        mark = [i for i, t in enumerate(lines) if t.startswith(README_MARK)]
        if mark:
            lines[mark[0]] = counts_line(data, src, root)
            files[readme] = "\n".join(lines)
    return files


def main(argv: list[str]) -> int:
    """Run `--check` or `--write`; give the exit code."""
    root = Path(__file__).resolve().parent.parent
    if "--root" in argv:
        root = Path(argv[argv.index("--root") + 1]).resolve()
    if "--write" not in argv and "--check" not in argv:
        print("usage: bibliography.py --check | --write [--root DIR]", file=sys.stderr)
        return 2
    src = scan_src(root)
    data = load(root)
    errs = check_data(root, src, data)
    if errs:
        print("\n".join(errs), file=sys.stderr)
        return 1
    for path, text in expected(root, src, data).items():
        same = path.exists() and path.read_text(encoding="utf-8") == text
        if "--write" in argv and not same:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
        elif "--check" in argv and not same:
            errs.append(
                f"{path.relative_to(root)}: differs from what --write gives; run "
                "python3 -I tools/bibliography.py --write"
            )
    if errs:
        print("\n".join(errs), file=sys.stderr)
    return 1 if errs else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
