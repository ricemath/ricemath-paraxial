"""Gate check of the text that a user reads: python3 -I tools/check_user_text.py [--self-test].

Reads README.md, CHANGELOG.md, */README.md, docs/*.md, docs/pages/, docs/guide/,
docs/validation/, the citation fields of spec/ (source, via, read, locator, note) and the
doc comments of src/. Fails, with file and line, on:
  - `plan row` or `plan rows`;
  - a task name: PARAXIAL- and at least three more words in capitals joined by `-`;
  - `Row ` or `task ` before a word that starts with PARAXIAL-.
Code blocks in Markdown are skipped. It does not read cobol/, PROVENANCE.md, PLAN.md,
docs/planning/, docs/expansion/ or docs/sources/: COBOL names such as RM-...-OK are real there.
The key `row:` of a spec file stays: no page shows it.
"""

import pathlib
import re
import sys
from collections.abc import Iterator

ROOT = pathlib.Path(__file__).resolve().parent.parent

# Work notes in docs/*.md that no page links to. Each entry: file name and the reason.
# Empty: the scan of the user text finds no problem without an exemption.
WORK_NOTES: dict[str, str] = {}

CITATION_KEYS = ("source", "via", "read", "locator", "note")

PATTERNS = [
    (
        re.compile(r"\bplan rows?\b", re.IGNORECASE),
        "`plan row` names a work item the user cannot look up",
    ),
    (re.compile(r"\bPARAXIAL-[A-Z0-9]+(?:-[A-Z0-9]+){2,}"), "task name in user text"),
    (re.compile(r"\b(?:Row|task) PARAXIAL-"), "`Row` or `task` before a task name"),
]


def problems(line: str) -> list[str]:
    """Return the problem texts found on one line of user text."""
    return [msg for pattern, msg in PATTERNS if pattern.search(line)]


def markdown_lines(path: pathlib.Path) -> Iterator[tuple[int, str]]:
    """Yield (number, text) of a Markdown file, skipping fenced code blocks."""
    fenced = False
    for number, text in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if text.lstrip().startswith("```"):
            fenced = not fenced
            continue
        if not fenced:
            yield number, text


def files_to_check() -> list[pathlib.Path]:
    """Return the Markdown files that users read, minus the work notes."""
    found = [ROOT / "README.md", ROOT / "CHANGELOG.md"]
    found += sorted(ROOT.glob("*/README.md"))
    found += sorted((ROOT / "docs").glob("*.md"))
    for folder in ("docs/pages", "docs/guide", "docs/validation"):
        found += sorted((ROOT / folder).rglob("*.md"))
    return [p for p in found if p.is_file() and p.name not in WORK_NOTES]


def _report(path: pathlib.Path, number: int, text: str) -> list[str]:
    """Return `file:line: problem` strings for one line of user text."""
    return [f"{path.relative_to(ROOT)}:{number}: {msg}" for msg in problems(text)]


def _markdown_errors() -> list[str]:
    """Problems in the Markdown pages that users read."""
    errors = []
    for path in files_to_check():
        for number, text in markdown_lines(path):
            errors += _report(path, number, text)
    return errors


def _spec_errors() -> list[str]:
    """Problems in the citation fields of spec/*.yaml."""
    errors = []
    for path in sorted((ROOT / "spec").glob("*.yaml")):
        for number, text in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
            match = re.match(r"\s*(\w+):\s*(.*)$", text)
            if match and match.group(1) in CITATION_KEYS:
                errors += _report(path, number, match.group(2))
    return errors


def _src_errors() -> list[str]:
    """Problems in the doc comments of src/**/*.rs."""
    errors = []
    for path in sorted((ROOT / "src").rglob("*.rs")):
        for number, text in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
            if re.match(r"\s*(///|//!)", text):
                errors += _report(path, number, text)
    return errors


def scan() -> list[str]:
    """Return one `file:line: problem` string per problem in the user text."""
    return _markdown_errors() + _spec_errors() + _src_errors()


def self_test() -> int:
    """Check that the rules fail on plan row and on a task name, and pass on a COBOL name."""
    assert problems("the plan row X is open"), "plan row must fail"
    assert problems("Plan Rows are listed"), "plan rows must fail"
    assert problems("see PARAXIAL-MODE-AMPLITUDES-RS here"), "task name must fail"
    assert problems("task PARAXIAL-MODE-AMPLITUDES-RS"), "task before name must fail"
    assert problems("Row PARAXIAL-PAGES-X"), "Row before name must fail"
    assert not problems("RM-PAYROLL-CHECK-OK is a COBOL name"), "COBOL name must pass"
    assert not problems("PARAXIAL-X is short"), "two words after PARAXIAL- is not a task name"
    print("check_user_text self-test: ok")
    return 0


def main() -> int:
    """Run the self-test with --self-test, else scan the user text and report problems."""
    if "--self-test" in sys.argv:
        return self_test()
    errors = scan()
    for error in errors:
        print(error, file=sys.stderr)
    if errors:
        print(f"check_user_text: {len(errors)} problem(s)", file=sys.stderr)
        return 1
    print("check_user_text: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
