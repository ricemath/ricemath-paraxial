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

KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
WORK_KINDS = {"paper", "book", "standard", "report", "dataset", "web", "code"}
READS = {"direct", "via", "none"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
README_MARK = "<!-- bibliography-counts -->"
BASE = "https://github.com/ricemath/ricemath-paraxial/blob/main/"
FN = re.compile(r"^(\s*)pub\s+(?:const\s+)?(?:unsafe\s+)?fn\s+(\w+)")
IMPL = re.compile(r"^impl(?:<[^>]*>)?\s+(\w+)")


def scan_src(root):
    """Give {name: (file, line index, module)} for each public function."""
    found = {}
    for path in sorted((root / "src").glob("*.rs")):
        kind = None
        lines = path.read_text(encoding="utf-8").split("\n")
        for i, line in enumerate(lines):
            if line.startswith("#[cfg(test)]"):
                break
            m = IMPL.match(line)
            if m:
                kind = None if " for " in line else m.group(1)
            elif line.startswith("}"):
                kind = None
            m = FN.match(line)
            if m and (len(m.group(1)) == 0 or (kind and len(m.group(1)) == 4)):
                name = f"{kind}::{m.group(2)}" if m.group(1) else m.group(2)
                found[name] = (path, i, path.stem)
    return found


def slug(heading):
    text = heading.strip().lower().replace("`", "")
    return re.sub(r"[^a-z0-9_ -]", "", text).replace(" ", "-")


def headings(path):
    """Give {slug: section text} of a method file."""
    out, name, body = {}, None, []
    for line in path.read_text(encoding="utf-8").split("\n"):
        m = re.match(r"#{2,6}\s+(.*)$", line)
        if m:
            if name is not None:
                out[name] = "\n".join(body)
            name, body = slug(m.group(1)), []
        else:
            body.append(line)
    if name is not None:
        out[name] = "\n".join(body)
    return out


def load(root):
    b = root / "docs" / "bibliography"
    data = {"works": {}, "funcs": {}, "gaps": {}, "first": set()}
    if (b / "works.toml").exists():
        data["works"] = tomllib.loads((b / "works.toml").read_text(encoding="utf-8"))
    if (b / "functions.toml").exists():
        data["funcs"] = tomllib.loads((b / "functions.toml").read_text(encoding="utf-8"))
    gap = root / "docs" / "missing-citations.txt"
    if gap.exists():
        for line in gap.read_text(encoding="utf-8").split("\n"):
            if line.strip():
                name, _, reason = line.partition("\t")
                data["gaps"][name] = reason.strip()
    first = b / "first-gaps.txt"
    if first.exists():
        data["first"] = {x.strip() for x in first.read_text(encoding="utf-8").split("\n") if x.strip()}
    return data


def entry_of(funcs, name):
    if name in funcs:
        return name, funcs[name]
    if "::" in name:
        star = name.split("::")[0] + "::*"
        if star in funcs:
            return star, funcs[star]
    return None, None


def good_ref(ref, works):
    work = works.get(ref.get("work"), {})
    loc = str(ref.get("locator", "")).strip()
    return (ref.get("read") in ("direct", "via") and loc not in ("", "missing")
            and work.get("kind") != "web")


def is_complete(data, root, name, seen=()):
    key, e = entry_of(data["funcs"], name)
    if e is None or name in seen:
        return False
    kind = e.get("kind")
    if kind == "same-as":
        return is_complete(data, root, e.get("of", ""), seen + (name,))
    if kind in ("definition", "derived"):
        sec = method_section(root, e)
        word = "**Definition.**" if kind == "definition" else "**Derivation.**"
        return sec is not None and word in sec
    return any(good_ref(r, data["works"]) for r in e.get("refs", []))


def method_section(root, e):
    target = e.get("method", "")
    path, _, anchor = target.partition("#")
    file = root / path
    if not path or not file.is_file():
        return None
    return headings(file).get(anchor)


def check_data(root, src, data):
    errs = []
    funcs, works, gaps, first = data["funcs"], data["works"], data["gaps"], data["first"]
    for name in sorted(src):
        key, e = entry_of(funcs, name)
        complete = is_complete(data, root, name)
        if e is None and name not in gaps:
            errs.append(f"{name}: no entry; add [\"{name}\"] to docs/bibliography/functions.toml "
                        "or the name and a reason to docs/missing-citations.txt")
        if name in gaps and complete:
            errs.append(f"{name}: complete, but listed in docs/missing-citations.txt; remove the line")
        if e is not None and not complete and name not in gaps:
            errs.append(f"{name}: not complete; add a line `{name}<TAB>reason` to docs/missing-citations.txt")
    for name in sorted(gaps):
        if name not in first:
            errs.append(f"{name}: gap name is not in docs/bibliography/first-gaps.txt (it only gets shorter)")
        if name not in src:
            errs.append(f"{name}: gap name does not exist in src/")
        if not gaps[name]:
            errs.append(f"{name}: gap line has no reason; write `{name}<TAB>reason`")
    for name in sorted(first):
        if name not in src:
            errs.append(f"{name}: name in first-gaps.txt does not exist in src/")
    for key, e in sorted(funcs.items()):
        exists = key in src or (key.endswith("::*") and any(n.startswith(key[:-1]) for n in src))
        if not exists:
            errs.append(f"{key}: name does not exist in src/")
        kind = e.get("kind")
        if kind not in KINDS:
            errs.append(f"{key}: kind must be one of {sorted(KINDS)}")
            continue
        if kind == "same-as":
            if e.get("refs"):
                errs.append(f"{key}: a same-as entry has no refs; remove them")
            if e.get("of") not in src:
                errs.append(f"{key}: same-as needs `of` = the name of an existing function")
            continue
        sec = method_section(root, e)
        if sec is None:
            errs.append(f"{key}: method heading is missing; write `method = \"docs/methods/<module>.md#<heading>\"` "
                        "and the section")
        for r in e.get("refs", []):
            if r.get("work") not in works:
                errs.append(f"{key}: ref names no work: {r.get('work')}; add it to docs/bibliography/works.toml")
            if r.get("read") not in READS:
                errs.append(f"{key}: read must be direct, via or none")
            if r.get("role") not in ROLES:
                errs.append(f"{key}: role must be one of {sorted(ROLES)}")
            if r.get("read") == "via" and r.get("via") not in works:
                errs.append(f"{key}: read via needs `via` = the key of a work that was read")
            if r.get("read") in ("direct", "via") and str(r.get("locator", "")).strip() in ("", "missing"):
                errs.append(f"{key}: a direct or via ref needs a locator that was read; "
                            "write read = \"none\" and locator = \"missing\" if not")
    for key, w in sorted(works.items()):
        for need in ("kind", "authors", "title", "year", "checked"):
            if need not in w:
                errs.append(f"{key}: work has no `{need}`")
        if w.get("kind") not in WORK_KINDS:
            errs.append(f"{key}: work kind must be one of {sorted(WORK_KINDS)}")
    return errs


def authors_text(w):
    return "; ".join(w.get("authors", []))


def work_text(w):
    parts = [f"{authors_text(w)} ({w.get('year')}). {w.get('title')}."]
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
        parts.append(w["url"])
    return " ".join(parts)


def read_words(ref):
    if ref.get("read") == "direct":
        return "read directly"
    if ref.get("read") == "via":
        return f"read through {ref.get('via')}"
    return "not read"


def bib_text(works):
    kinds = {"paper": "article", "book": "book", "report": "techreport"}
    out = []
    for key, w in sorted(works.items()):
        out.append(f"@{kinds.get(w.get('kind'), 'misc')}{{{key},")
        out.append("  author = {" + " and ".join(w.get("authors", [])) + "},")
        out.append("  title = {" + str(w.get("title")) + "},")
        out.append(f"  year = {{{w.get('year')}}},")
        for f, b in (("container", "journal"), ("volume", "volume"), ("issue", "number"),
                     ("pages", "pages"), ("publisher", "publisher"), ("edition", "edition"),
                     ("doi", "doi"), ("url", "url")):
            if w.get(f):
                out.append(f"  {b} = {{{w[f]}}},")
        out.append("}")
        out.append("")
    return "\n".join(out)


def page_text(data, src):
    works, funcs = data["works"], data["funcs"]
    uses = {k: [] for k in works}
    for name, e in sorted(funcs.items()):
        for r in e.get("refs", []):
            if r.get("work") in uses:
                uses[r["work"]].append((name, r))
    out = ["# Bibliography", "",
           "Each work below, the functions that use it, and whether anyone read it. "
           "Publication data checked in a register prove the data, not that the work was read.", ""]
    for key, w in sorted(works.items()):
        out += [f"## {key}", "", work_text(w), "", f"Data checked: {w.get('checked')}.", ""]
        if not uses[key]:
            out += ["No function uses this work yet.", ""]
        for name, r in uses[key]:
            out.append(f"- `{name}`: {r.get('role')}, locator {r.get('locator')}, {read_words(r)}.")
        if uses[key]:
            out.append("")
    gaps = data["gaps"]
    out += ["## Functions without a complete source", "",
            f"{len(gaps)} of {len(src)} public functions are in docs/missing-citations.txt.", ""]
    return "\n".join(out).rstrip("\n") + "\n"


def refs_block(data, root, name):
    """Give the rustdoc lines (no prefix) of the References part, or None."""
    key, e = entry_of(data["funcs"], name)
    if e is None or key.endswith("::*"):
        return None
    lines = ["# References"]
    if e["kind"] == "same-as":
        lines.append(f"Same method and sources as `{e.get('of')}`.")
    else:
        lines.append(f"Method: {e.get('method')} (kind: {e['kind']}).")
        for r in e.get("refs", []):
            w = data["works"].get(r.get("work"), {})
            lines.append(f"- {work_text(w)} Locator: {r.get('locator')}; {read_words(r)}.")
    if name in data["gaps"]:
        lines.append(f"Source not complete yet: {data['gaps'][name]}.")
    out = []
    for text in lines:
        out += textwrap.wrap(text, 92, subsequent_indent="  " if text.startswith("- ") else "",
                             break_on_hyphens=False, break_long_words=False)
    return out


def doc_span(lines, fn_line):
    """Give (start, end) of the doc block above the function; end is exclusive."""
    i = fn_line - 1
    while i >= 0 and not lines[i].lstrip().startswith("///"):
        s = lines[i].strip()
        if not s or s.endswith("}") or s.endswith(";"):
            return fn_line, fn_line
        i -= 1
    if i < 0:
        return fn_line, fn_line
    end = i + 1
    while i >= 0 and lines[i].lstrip().startswith("///"):
        i -= 1
    return i + 1, end


def rewrite_src(data, root, src):
    """Give {path: new text} of the source files with the References parts set."""
    by_file = {}
    for name, (path, line, _) in src.items():
        by_file.setdefault(path, []).append((line, name))
    out = {}
    for path, items in by_file.items():
        lines = path.read_text(encoding="utf-8").split("\n")
        for line, name in sorted(items, reverse=True):
            block = refs_block(data, root, name)
            start, end = doc_span(lines, line)
            if start == end:
                continue
            indent = re.match(r"\s*", lines[start]).group(0)
            doc = lines[start:end]
            heads = [j for j, t in enumerate(doc) if t.strip() == "/// # References"]
            if heads:
                j = heads[0]
                k = j + 1
                while k < len(doc) and not re.match(r"\s*/// # ", doc[k]):
                    k += 1
                del doc[j:k]
            if block:
                new = [f"{indent}/// {t}" for t in block] + [f"{indent}///"]
                further = [j for j, t in enumerate(doc) if t.strip() == "/// # Further reading"]
                if further:
                    doc[further[0]:further[0]] = new
                else:
                    doc += [f"{indent}///"] + new[:-1]
            lines[start:end] = doc
        out[path] = "\n".join(lines)
    return out


def rewrite_functions_page(data, root, text):
    lines = text.split("\n")
    for name in sorted(data["funcs"]):
        if "::" in name:
            continue
        e = data["funcs"][name]
        idx = [i for i, t in enumerate(lines) if t == f"### {name}"]
        if not idx:
            continue
        start = idx[0] + 1
        end = start
        while end < len(lines) and not lines[end].startswith("#"):
            end += 1
        body = [t for t in lines[start:end] if not t.startswith("**Sources:**")]
        while body and not body[-1].strip():
            body.pop()
        if e["kind"] == "same-as":
            note = f"Same method and sources as `{e.get('of')}`."
        else:
            note = f"How it works: {e.get('method')}."
            refs = [f"{data['works'].get(r['work'], {}).get('title')} ({read_words(r)})"
                    for r in e.get("refs", [])]
            note += " Sources: " + ("; ".join(refs) if refs else "none named") + "."
        if name in data["gaps"]:
            note += f" Not complete yet: {data['gaps'][name]}."
        body += ["", f"**Sources:** {note}", ""]
        lines[start:end] = body
    return "\n".join(lines)


def counts_line(data, src, root):
    total = len(src)
    done = sum(1 for n in src if is_complete(data, root, n))
    return (f"{README_MARK} Sources: {done} of {total} public functions have a complete source "
            f"entry; see [the bibliography]({BASE}docs/pages/bibliography.md).")


def expected(root, src, data):
    """Give {path: text} of every file that --write makes."""
    files = {
        root / "docs/bibliography/works.bib": bib_text(data["works"]),
        root / "docs/pages/bibliography.md": page_text(data, src),
    }
    files.update(rewrite_src(data, root, src))
    page = root / "docs/pages/functions.md"
    if page.exists():
        files[page] = rewrite_functions_page(data, root, page.read_text(encoding="utf-8"))
    readme = root / "README.md"
    if readme.exists():
        lines = readme.read_text(encoding="utf-8").split("\n")
        mark = [i for i, t in enumerate(lines) if t.startswith(README_MARK)]
        if mark:
            lines[mark[0]] = counts_line(data, src, root)
            files[readme] = "\n".join(lines)
    return files


def main(argv):
    root = Path(__file__).resolve().parent.parent
    if "--root" in argv:
        root = Path(argv[argv.index("--root") + 1]).resolve()
    if "--write" not in argv and "--check" not in argv:
        print("usage: bibliography.py --check | --write [--root DIR]", file=sys.stderr)
        return 2
    src = scan_src(root)
    data = load(root)
    errs = check_data(root, src, data)
    if "--write" in argv:
        if errs:
            print("\n".join(errs), file=sys.stderr)
            return 1
        for path, text in expected(root, src, data).items():
            path.parent.mkdir(parents=True, exist_ok=True)
            if not path.exists() or path.read_text(encoding="utf-8") != text:
                path.write_text(text, encoding="utf-8")
        return 0
    for path, text in expected(root, src, data).items():
        if not path.exists() or path.read_text(encoding="utf-8") != text:
            errs.append(f"{path.relative_to(root)}: differs from what --write gives; run "
                        "python3 -I tools/bibliography.py --write")
    if errs:
        print("\n".join(errs), file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
