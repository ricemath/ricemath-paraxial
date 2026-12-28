"""Check .github/workflows/nuget.yml: builds only (no publish, no key), actions are pinned.

Usage: check_workflow.py <nuget.yml>
"""

import re
import sys
from pathlib import Path

TRIGGERS = (
    r"on:\n  push:\n    tags: \['v\*'\]\n    branches: \['nuget/\*\*'\]"
    r"\n  workflow_dispatch:"
)
FORBIDDEN = ("dotnet nuget push", "NUGET_API_KEY", "secrets.", "id-token")


def _check_uses(text: str) -> list[str]:
    errors: list[str] = []
    uses = re.findall(r"^\s*-?\s*uses:\s*(\S+)", text, re.MULTILINE)
    if not uses:
        errors.append("no uses: line found")
    for ref in uses:
        if not re.fullmatch(r"[\w.-]+/[\w./-]+@[0-9a-f]{40}", ref):
            errors.append(f"action is not pinned to a full commit id: {ref}")
        if ref.lower().startswith("ricemath/"):
            errors.append(f"uses: names a workflow of another repository: {ref}")
    return errors


def _check_no_publish(text: str) -> list[str]:
    errors = [f"forbidden text in the workflow: {w}" for w in FORBIDDEN if w in text]
    if "\n  publish:" in text:
        errors.append("a publish job is not allowed")
    if "name: nuget-package" not in text:
        errors.append("the artifact nuget-package is not uploaded")
    return errors


def main(path: str) -> int:
    """Check the workflow file at path and return the exit status."""
    text = Path(path).read_text(encoding="utf-8")
    errors = _check_uses(text)
    if not re.search(TRIGGERS, text):
        errors.append("the triggers are not exactly a v* tag, nuget/** branches and a manual start")
    errors += _check_no_publish(text)
    for error in errors:
        print(f"{path}: {error}")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
