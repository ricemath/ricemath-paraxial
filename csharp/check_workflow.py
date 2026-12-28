"""Check .github/workflows/nuget.yml: only a v* tag publishes, actions are pinned.

Usage: check_workflow.py <nuget.yml>
"""

import re
import sys
from pathlib import Path

TRIGGERS = r"on:\n  push:\n    tags: \['v\*'\]\n  workflow_dispatch:"
TAG_ONLY = "github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')"
PUBLISH_NEEDS = (
    (TAG_ONLY, "the publish job does not need a v* tag push"),
    ("environment: nuget", "the publish job does not use the environment nuget"),
    ("NUGET_API_KEY is not set", "the publish job has no clear message for a missing secret"),
    ("already on NuGet", "the publish job does not skip a version that is on NuGet"),
)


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


def _check_publish(text: str) -> list[str]:
    publish = text.partition("\n  publish:")[2]
    if not publish:
        return ["no publish job"]
    errors = [msg for needle, msg in PUBLISH_NEEDS if needle not in publish]
    if text.count("dotnet nuget push") != 1 or "dotnet nuget push" not in publish:
        errors.append("dotnet nuget push must appear once, in the publish job")
    return errors


def main(path: str) -> int:
    """Check the workflow file at path and return the exit status."""
    text = Path(path).read_text(encoding="utf-8")
    errors = _check_uses(text)
    if not re.search(TRIGGERS, text):
        errors.append("the triggers are not exactly a v* tag and a manual start")
    errors += _check_publish(text)
    for error in errors:
        print(f"{path}: {error}")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
