"""Require Usage, Examples, See also, and fallible-function Errors rustdoc sections.

Run with python3 -I tools/lint/check_fn_docs.py. Only the standard library is used.
Scan src/**/*.rs for unrestricted public functions, including const/async functions
and associated functions. Read their leading /// docs across item attributes.
Comments, string literals and fenced examples are not declarations or headings.
This source-style check is not a Rust parser; rustdoc in the gate checks doc links.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
LITERAL = re.compile(
    r'//[^\n]*|/\*|\br(?P<hashes>\#*)".*?"(?P=hashes)'
    r'|"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\\n])\'',
    re.DOTALL,
)
FUNCTION = re.compile(r"\bpub\s+(?:(?:const|async|unsafe|extern)\s+)*fn\s+(\w+)")


def code_only(source: str) -> str:
    """Mask comments and literals with spaces, preserving offsets and newlines."""
    parts = []
    offset = 0
    while match := LITERAL.search(source, offset):
        end = match.end()
        if match.group() == "/*":
            depth = 1
            for marker in re.finditer(r"/\*|\*/", source[end:]):
                depth += 1 if marker.group() == "/*" else -1
                if depth == 0:
                    end += marker.end()
                    break
            else:
                end = len(source)
        parts.extend((
            source[offset:match.start()], re.sub(r"[^\n]", " ", source[match.start():end]),
        ))
        offset = end
    parts.append(source[offset:])
    return "".join(parts)


def doc_start(code: str, end: int) -> int:
    """Find the beginning of leading comments, whitespace and outer attributes."""
    pos = end
    while pos:
        if code[pos - 1].isspace():
            pos -= 1
        elif code[pos - 1] == "]":
            depth = 1
            start = pos - 1
            while start and depth:
                start -= 1
                depth += {"]": 1, "[": -1}.get(code[start], 0)
            if start and code[start - 1] == "#":
                pos = start - 1
            else:
                break
        else:
            break
    return pos


def headings(docs: str) -> set[str]:
    """Return exact section headings outside fenced code in leading /// comments."""
    found = set()
    fence = ""
    for raw_line in docs.splitlines():
        line = raw_line.strip()
        if not line.startswith("///") or line.startswith("////"):
            continue
        text = line[3:].strip()
        if marker := re.match(r"(`{3,}|~{3,})", text):
            if not fence:
                fence = marker.group()
            elif text.startswith(fence):
                fence = ""
        elif not fence and text.startswith("# "):
            found.add(text[2:].strip())
    return found


def check_source(source: str, path: str) -> list[str]:
    """Return path:line diagnostics for missing sections on public functions."""
    if "generated" in pathlib.PurePosixPath(path).parts:
        return []
    code = code_only(source)
    faults = []
    for match in FUNCTION.finditer(code):
        end = re.search(r"[;{]", code[match.end():])
        signature = code[match.end():match.end() + end.start()] if end else code[match.end():]
        required = ["Usage", "Examples", "See also"]
        if re.search(r"->\s*(?:\w+\s*::\s*)*Result\s*<", signature):
            required.append("Errors")
        present = headings(source[doc_start(code, match.start()):match.start()])
        missing = [f"# {name}" for name in required if name not in present]
        if missing:
            line = source.count("\n", 0, match.start()) + 1
            faults.append(f'{path}:{line}: {match[1]}: missing {", ".join(missing)}')
    return faults


def main() -> int:
    """Check every Rust source file in src and return a failing exit code on faults."""
    faults = []
    for path in sorted((ROOT / "src").rglob("*.rs")):
        faults.extend(check_source(path.read_text(encoding="utf-8"), str(path.relative_to(ROOT))))
    for fault in faults:
        print(fault)
    if faults:
        return 1
    print("public function rustdoc sections: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
